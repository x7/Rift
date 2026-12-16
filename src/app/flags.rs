use std::collections::BTreeMap;

use serde_json::Value;

use crate::App;
use crate::client::linux::SoberConfig;
use crate::views::settings::flags::parse_flag_value;

impl App {
    pub fn reload_sober_config(&mut self) {
        if self.sober_config.is_none() {
            return;
        }

        if let Some(config) = SoberConfig::load() {
            self.flags = config.fast_flags();
            self.sober_config = Some(config);
        }
    }

    pub fn edit_flags(&mut self, change: impl FnOnce(&mut BTreeMap<String, Value>)) {
        if let Some(config) = self.sober_config.as_mut() {
            let result = config.edit(|latest| {
                let mut flags = latest.fast_flags();
                change(&mut flags);
                latest.set_fast_flags(&flags);
            });
            self.flags = config.fast_flags();
            self.report_result(result, "Saved to Sober");
            return;
        }

        change(&mut self.flags);
        self.store.fast_flags = self.flags.clone();
        self.store.save();
        self.show_toast("Saved, applies next launch", true);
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
