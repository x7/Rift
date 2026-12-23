pub mod session;

use std::fs;
use std::io::Write;
use std::path::PathBuf;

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
        fs::read_to_string(accounts_file()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let path = accounts_file();
        let _ = fs::create_dir_all(store::data_directory());
        let text = serde_json::to_string_pretty(self).unwrap_or_default();

        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

        if let Ok(mut file) = options.open(&path) {
            let _ = file.write_all(text.as_bytes());
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
        }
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

    pub fn remove(&mut self, id: u64) {
        self.list.retain(|account| account.id != id);
        if self.active == Some(id) {
            self.active = self.list.first().map(|account| account.id);
        }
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
