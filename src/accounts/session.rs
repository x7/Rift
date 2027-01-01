use anyhow::Result;

use crate::App;
use crate::accounts::{Account, Accounts};
use crate::app::Message;
use crate::roblox::auth::{self, CurrentUser, QuickLoginCode, QuickLoginStatus};
use crate::roblox::friends::{self, Friend};
use crate::roblox::http;

const POLL_INTERVAL: f64 = 2.0;
const FRIENDS_REFRESH_INTERVAL: f64 = 90.0;

#[derive(Default)]
pub struct Login {
    pub code: Option<QuickLoginCode>,
    pub linked_account: Option<String>,
    pub error: Option<String>,
    pub busy: bool,
    pub finishing: bool,
    pub next_poll_at: f64,
}

impl Login {
    fn take_code(&mut self, result: Result<QuickLoginCode>, now: f64) {
        self.busy = false;
        self.linked_account = None;
        match result {
            Ok(code) => {
                self.code = Some(code);
                self.next_poll_at = now + POLL_INTERVAL;
            }
            Err(error) => self.error = Some(format!("Couldn't get a sign in code: {error}")),
        }
    }

    fn take_linked_account(&mut self, name: Option<String>) {
        self.error = None;
        self.linked_account = name;
    }
}

#[derive(Default)]
pub struct FriendsList {
    pub list: Option<Vec<Friend>>,
    pub failed: bool,
}

impl FriendsList {
    fn finish(&mut self, result: Result<Vec<Friend>>) -> Result<()> {
        self.failed = result.is_err();
        self.list = Some(result?);

        Ok(())
    }
}

fn finish_login(code: QuickLoginCode) -> Result<Account> {
    let cookie = auth::finish_quick_login(&code)?;
    let current_user = auth::fetch_current_user(&cookie)?;
    let robux = auth::fetch_robux(&cookie, current_user.id).ok();

    Ok(Account { id: current_user.id, name: current_user.name, display_name: current_user.display_name, cookie, robux })
}

impl App {
    fn current_time(&self) -> f64 {
        self.context.input(|input| input.time)
    }

    fn update_accounts<T>(&mut self, change: impl FnOnce(&mut Accounts) -> T) -> T {
        let cookie = self.accounts.cookie();
        let result = change(&mut self.accounts);
        if self.accounts.cookie() != cookie {
            self.friends = FriendsList::default();
            self.refresh_account();
        }

        result
    }

    pub fn reload_accounts(&mut self) {
        self.update_accounts(Accounts::reload);
    }

    pub fn start_login(&mut self) {
        self.menu_open = false;
        self.login = Some(Login { busy: true, ..Default::default() });
        self.spawn(|| Message::LoginCode(auth::create_quick_login()));
    }

    pub fn cancel_login(&mut self) {
        let code = self.login.take().and_then(|login| login.code);
        if let Some(code) = code {
            self.spawn(move || {
                auth::cancel_quick_login(&code);
                Message::Done
            });
        }
    }

    pub fn on_login_code(&mut self, result: Result<QuickLoginCode>) {
        let now = self.current_time();
        if let Some(login) = self.login.as_mut() {
            login.take_code(result, now);
        }
    }

    pub fn poll_login(&mut self) {
        let now = self.current_time();
        let login = match self.login.as_mut() {
            Some(login) => login,
            None => return,
        };

        self.context.request_repaint_after(std::time::Duration::from_millis(500));
        if login.busy || login.finishing || now < login.next_poll_at {
            return;
        }

        let code = match login.code.clone() {
            Some(code) => code,
            None => return,
        };

        login.busy = true;
        self.spawn(move || Message::LoginStatus(auth::fetch_quick_login_status(&code)));
    }

    pub fn on_login_status(&mut self, result: Result<QuickLoginStatus>) {
        let now = self.current_time();
        let login = match self.login.as_mut() {
            Some(login) => login,
            None => return,
        };

        login.busy = false;
        login.next_poll_at = now + POLL_INTERVAL;
        let status = match result {
            Ok(status) => status,
            Err(_) => return self.renew_login_code(),
        };

        match status.status.as_str() {
            "UserLinked" => login.take_linked_account(status.account_name),
            "Validated" => {
                let code = login.code.clone();
                login.error = None;
                login.finishing = true;
                if let Some(code) = code {
                    self.spawn(move || Message::SignedIn(finish_login(code)));
                }
            }
            "Cancelled" | "Expired" => self.renew_login_code(),
            _ => {}
        }
    }

    fn renew_login_code(&mut self) {
        if let Some(login) = self.login.as_mut() {
            login.busy = true;
            login.code = None;
            self.spawn(|| Message::LoginCode(auth::create_quick_login()));
        }
    }

    pub fn on_signed_in(&mut self, result: Result<Account>) {
        let account = match result {
            Ok(account) => account,
            Err(error) => {
                if let Some(login) = self.login.as_mut() {
                    login.finishing = false;
                    login.error = Some(error.to_string());
                }

                return self.renew_login_code();
            }
        };

        self.login = None;
        self.show_toast(format!("Signed in as {}", account.display_name), true);
        self.update_accounts(|accounts| accounts.edit(|latest| latest.add_or_update(account)));
    }

    pub fn refresh_account(&mut self) {
        let account = match self.accounts.active() {
            Some(account) => account.clone(),
            None => return,
        };

        self.spawn(move || {
            let result = auth::fetch_current_user(&account.cookie).and_then(|current_user| {
                let robux = auth::fetch_robux(&account.cookie, current_user.id).ok();

                Ok((current_user, robux))
            });

            Message::AccountRefreshed(account, result)
        });
        self.refresh_friends();
    }

    pub fn on_account_refreshed(&mut self, account: Account, result: Result<(CurrentUser, Option<u64>)>) {
        let (current_user, robux) = match result {
            Ok(loaded) => loaded,
            Err(error) => return self.on_session_failed(account, error),
        };

        self.update_accounts(|accounts| {
            accounts.edit(|latest| {
                if let Some(saved) = latest.list.iter_mut().find(|saved| saved.id == account.id) {
                    saved.refresh(current_user, robux);
                }
            })
        });
    }

    fn on_session_failed(&mut self, account: Account, error: anyhow::Error) {
        if !error.is::<http::SessionExpired>() {
            return;
        }

        if let Some(removed) = self.update_accounts(|accounts| accounts.edit(|latest| latest.remove_expired(&account))) {
            self.show_toast(format!("{} was signed out on Roblox's side, sign in again", removed.display_name), false);
        }
    }

    pub fn switch_account(&mut self, id: u64) {
        self.menu_open = false;
        if self.accounts.active == Some(id) {
            return;
        }

        self.update_accounts(|accounts| accounts.edit(|latest| latest.switch_to(id)));
    }

    pub fn sign_out(&mut self, id: u64) {
        self.menu_open = false;
        let account = match self.update_accounts(|accounts| accounts.edit(|latest| latest.remove(id))) {
            Some(account) => account,
            None => return,
        };

        self.show_toast(format!("Signed out of {}", account.display_name), true);
        self.spawn(move || {
            auth::logout(&account.cookie);
            Message::Done
        });
    }

    pub fn refresh_friends(&mut self) {
        let account = match self.accounts.active() {
            Some(account) => account.clone(),
            None => return,
        };

        self.friends.failed = false;
        self.friends_loaded_at = self.current_time();
        self.spawn(move || {
            let result = friends::list(&account.cookie, account.id);

            Message::FriendsLoaded(account, result)
        });
    }

    pub fn poll_friends(&mut self) {
        if self.accounts.active.is_none() || self.current_time() - self.friends_loaded_at < FRIENDS_REFRESH_INTERVAL {
            return;
        }

        self.refresh_friends();
    }

    pub fn on_friends_loaded(&mut self, account: Account, result: Result<Vec<Friend>>) {
        if self.accounts.cookie().as_ref() != Some(&account.cookie) {
            return;
        }

        if let Err(error) = self.friends.finish(result) {
            self.on_session_failed(account, error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roblox::friends::Presence;

    fn fresh_code(code: &str) -> Result<QuickLoginCode> {
        Ok(QuickLoginCode { code: code.into(), private_key: "key".into() })
    }

    #[test]
    fn a_failed_sign_in_stays_on_screen_after_the_new_code_arrives() {
        let mut login = Login { error: Some("Roblox wants an extra check for this sign in, try again in a minute".into()), busy: true, ..Default::default() };

        login.take_code(fresh_code("ABC123"), 10.0);
        assert_eq!(login.code.as_ref().map(|code| code.code.as_str()), Some("ABC123"));
        assert_eq!(login.error.as_deref(), Some("Roblox wants an extra check for this sign in, try again in a minute"));
        assert!(!login.busy);

        login.take_linked_account(Some("builder".into()));
        assert_eq!(login.error, None);
        assert_eq!(login.linked_account.as_deref(), Some("builder"));
    }

    #[test]
    fn a_code_that_cannot_be_fetched_says_so() {
        let mut login = Login { busy: true, ..Default::default() };

        login.take_code(Err(anyhow::anyhow!("timed out")), 0.0);
        assert_eq!(login.error.as_deref(), Some("Couldn't get a sign in code: timed out"));
        assert!(login.code.is_none());
    }

    fn friend(id: u64) -> Friend {
        Friend { id, name: format!("u{id}"), display_name: format!("U{id}"), presence: Presence::Online, place_id: None, server_id: None, location: String::new() }
    }

    fn shown(friends: &FriendsList) -> Option<Vec<u64>> {
        friends.list.as_ref().map(|list| list.iter().map(|friend| friend.id).collect())
    }

    #[test]
    fn a_refresh_that_fails_keeps_the_friends_already_loaded() {
        let mut friends = FriendsList::default();
        friends.finish(Ok(vec![friend(1), friend(2)])).unwrap();

        assert!(friends.finish(Err(anyhow::anyhow!("Roblox answered 429"))).is_err());
        assert_eq!(shown(&friends), Some(vec![1, 2]));

        friends.finish(Ok(vec![friend(2)])).unwrap();
        assert_eq!(shown(&friends), Some(vec![2]));
        assert!(!friends.failed);
    }

    #[test]
    fn a_first_load_that_fails_is_not_an_empty_friends_list() {
        let mut friends = FriendsList::default();

        assert!(friends.finish(Err(anyhow::anyhow!("timed out"))).is_err());
        assert_eq!(shown(&friends), None);
        assert!(friends.failed);
    }
}
