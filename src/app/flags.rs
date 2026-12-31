use std::collections::BTreeMap;

use serde_json::Value;

use crate::App;
use crate::client::Os;
use crate::client::linux::SoberConfig;
use crate::views::settings::flags::parse_flag_value;

impl App {
    pub fn reload_settings(&mut self) {
        self.store.reload();
        if self.sober_config.is_none() {
            self.flags = self.store.fast_flags.clone();
        }

        self.reload_sober_config();
    }

    pub fn reload_sober_config(&mut self) {
        if self.os != Os::Linux {
            return;
        }

        if let Some(config) = SoberConfig::load() {
            self.flags = config.fast_flags();
            self.sober_config = Some(config);
            self.move_pending_flags_to_sober();
        }
    }

    fn move_pending_flags_to_sober(&mut self) {
        if self.store.fast_flags.is_empty() {
            return;
        }

        let pending = self.store.fast_flags.clone();
        let saved = self.edit_flags(|flags| {
            for (key, value) in pending {
                flags.entry(key).or_insert(value);
            }
        });

        if saved {
            self.store.edit(|store| store.fast_flags.clear());
        }
    }

    pub fn edit_flags(&mut self, change: impl FnOnce(&mut BTreeMap<String, Value>)) -> bool {
        if let Some(config) = self.sober_config.as_mut() {
            let result = config.edit(|latest| {
                let mut flags = latest.fast_flags();
                change(&mut flags);
                latest.set_fast_flags(&flags);
            });
            self.flags = config.fast_flags();
            let saved = result.is_ok();
            self.report_result(result, "Saved to Sober");

            return saved;
        }

        self.store.edit(|store| change(&mut store.fast_flags));
        self.flags = self.store.fast_flags.clone();
        self.show_toast("Saved, applies next launch", true);

        true
    }

    pub fn add_flag(&mut self) {
        let key = self.flag_key.trim().to_string();
        if key.is_empty() || self.flag_value.trim().is_empty() {
            self.show_toast("Give the flag a name and a value", false);
            return;
        }

        let value = parse_flag_value(self.flag_value.trim());
        self.flag_key.clear();
        self.flag_value.clear();
        self.edit_flags(|flags| {
            flags.insert(key, value);
        });
    }
}
