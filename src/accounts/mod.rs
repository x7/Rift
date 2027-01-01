pub mod session;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::app::store;
use crate::roblox::auth::CurrentUser;

#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: u64,
    pub name: String,
    #[serde(alias = "display")]
    pub display_name: String,
    pub cookie: String,
    #[serde(default)]
    pub robux: Option<u64>,
}

impl Account {
    pub fn refresh(&mut self, user: CurrentUser, robux: Option<u64>) {
        self.name = user.name;
        self.display_name = user.display_name;
        if robux.is_some() {
            self.robux = robux;
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Accounts {
    pub list: Vec<Account>,
    pub active: Option<u64>,
}

fn accounts_file() -> PathBuf {
    store::data_directory().join("accounts.json")
}

impl Accounts {
    pub fn load() -> Self {
        let mut accounts = Self::default();
        accounts.reload();

        accounts
    }

    pub fn reload(&mut self) {
        self.reload_from(&accounts_file());
    }

    pub fn edit<T>(&mut self, change: impl FnOnce(&mut Self) -> T) -> T {
        self.edit_at(&accounts_file(), change)
    }

    fn reload_from(&mut self, path: &Path) {
        let latest = fs::read_to_string(path).ok().and_then(|text| serde_json::from_str::<Self>(&text).ok());
        if let Some(latest) = latest {
            self.list = latest.list;
            self.active = self.active().map(|account| account.id).or(latest.active);
        }
    }

    fn edit_at<T>(&mut self, path: &Path, change: impl FnOnce(&mut Self) -> T) -> T {
        self.reload_from(path);
        let result = change(self);
        self.save_to(path);

        result
    }

    fn save_to(&self, path: &Path) {
        let temp_path = path.with_extension("json.tmp");
        let _ = fs::create_dir_all(path.parent().unwrap_or(path));

        if self.write_private(&temp_path).is_ok() {
            let _ = fs::rename(&temp_path, path);
        }
    }

    fn write_private(&self, path: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).unwrap_or_default();

        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

        let mut file = options.open(path)?;
        #[cfg(unix)]
        file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;

        file.write_all(text.as_bytes())
    }

    pub fn active(&self) -> Option<&Account> {
        self.list.iter().find(|account| Some(account.id) == self.active)
    }

    pub fn cookie(&self) -> Option<String> {
        self.active().map(|account| account.cookie.clone())
    }

    pub fn add_or_update(&mut self, account: Account) {
        self.active = Some(account.id);
        match self.list.iter_mut().find(|existing| existing.id == account.id) {
            Some(slot) => *slot = account,
            None => self.list.push(account),
        }
    }

    pub fn switch_to(&mut self, id: u64) {
        if self.list.iter().any(|account| account.id == id) {
            self.active = Some(id);
        }
    }

    pub fn remove(&mut self, id: u64) -> Option<Account> {
        let index = self.list.iter().position(|account| account.id == id)?;
        let removed = self.list.remove(index);
        if self.active == Some(id) {
            self.active = self.list.first().map(|account| account.id);
        }

        Some(removed)
    }

    pub fn remove_expired(&mut self, expired: &Account) -> Option<Account> {
        let signed_in_again = self.list.iter().any(|account| account.id == expired.id && account.cookie != expired.cookie);

        if signed_in_again { None } else { self.remove(expired.id) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_account(id: u64) -> Account {
        Account { id, name: format!("u{id}"), display_name: format!("U{id}"), cookie: "x".into(), robux: None }
    }

    #[test]
    fn switching_and_removing_keeps_an_active_account() {
        let mut account = Accounts::default();
        account.add_or_update(test_account(1));
        account.add_or_update(test_account(2));
        assert_eq!(account.active, Some(2));

        account.add_or_update(test_account(1));
        assert_eq!(account.list.len(), 2);
        assert_eq!(account.active, Some(1));

        account.remove(1);
        assert_eq!(account.active, Some(2));
        account.remove(2);
        assert_eq!(account.active, None);
    }

    fn with_accounts_file(name: &str, test: impl FnOnce(&Path)) {
        let directory = std::env::temp_dir().join(format!("rift-{name}-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        test(&directory.join("accounts.json"));
        fs::remove_dir_all(&directory).unwrap();
    }

    fn two_windows(path: &Path, ids: &[u64]) -> (Accounts, Accounts) {
        let (mut first, mut second) = (Accounts::default(), Accounts::default());
        for id in ids {
            first.edit_at(path, |accounts| accounts.add_or_update(test_account(*id)));
        }
        second.reload_from(path);

        (first, second)
    }

    fn ids(accounts: &Accounts) -> Vec<u64> {
        accounts.list.iter().map(|account| account.id).collect()
    }

    #[test]
    fn an_account_added_in_one_window_survives_the_other() {
        with_accounts_file("accounts-added", |path| {
            let (mut first, mut second) = two_windows(path, &[1, 2]);

            second.edit_at(path, |accounts| accounts.add_or_update(test_account(3)));
            first.edit_at(path, |accounts| accounts.switch_to(1));
            assert_eq!(ids(&first), [1, 2, 3]);

            second.reload_from(path);
            assert_eq!(ids(&second), [1, 2, 3]);
            assert_eq!((first.active, second.active), (Some(1), Some(3)));
        });
    }

    #[test]
    fn an_account_signed_out_in_one_window_stays_signed_out() {
        with_accounts_file("accounts-signed-out", |path| {
            let (mut first, mut second) = two_windows(path, &[1, 2]);

            assert_eq!(first.edit_at(path, |accounts| accounts.remove(2)).map(|account| account.id), Some(2));
            second.edit_at(path, |accounts| accounts.switch_to(2));
            assert_eq!(ids(&second), [1]);
            assert_eq!(second.active, Some(1));

            first.edit_at(path, |accounts| accounts.remove(1));
            second.reload_from(path);
            assert!(second.list.is_empty());
            assert_eq!(second.active, None);
        });
    }

    #[test]
    fn an_old_session_ending_keeps_the_newer_sign_in() {
        with_accounts_file("accounts-again", |path| {
            let (mut first, mut second) = two_windows(path, &[1]);
            let old = second.list[0].clone();

            first.edit_at(path, |accounts| accounts.remove(1));
            first.edit_at(path, |accounts| accounts.add_or_update(Account { cookie: "newer".into(), ..test_account(1) }));
            assert!(second.edit_at(path, |accounts| accounts.remove_expired(&old)).is_none());
            assert_eq!(second.cookie().as_deref(), Some("newer"));

            let newer = second.list[0].clone();
            assert!(second.edit_at(path, |accounts| accounts.remove_expired(&newer)).is_some());
            assert!(second.list.is_empty());
        });
    }

    #[test]
    fn an_accounts_file_that_cannot_be_read_keeps_what_the_window_has() {
        with_accounts_file("accounts-unreadable", |path| {
            let (mut first, mut second) = two_windows(path, &[1]);
            fs::write(path, "{ cut sho").unwrap();

            first.edit_at(path, |accounts| accounts.add_or_update(test_account(2)));
            second.reload_from(path);
            assert_eq!(ids(&second), [1, 2]);

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o777, 0o600);
            }
        });
    }

    fn signed_in_as(name: &str) -> CurrentUser {
        CurrentUser { id: 1, name: name.into(), display_name: name.to_uppercase() }
    }

    #[test]
    fn a_balance_that_cannot_be_read_keeps_the_last_one() {
        let mut account = Account { robux: Some(1250), ..test_account(1) };

        account.refresh(signed_in_as("builder"), None);
        assert_eq!(account.robux, Some(1250));
        assert_eq!(account.name, "builder");
        assert_eq!(account.display_name, "BUILDER");

        account.refresh(signed_in_as("builder"), Some(80));
        assert_eq!(account.robux, Some(80));

        let mut fresh = test_account(2);
        fresh.refresh(signed_in_as("newcomer"), None);
        assert_eq!(fresh.robux, None);
    }
}
