use crate::App;

impl App {
    pub fn save_flags(&mut self) {
        if let Some(config) = self.sober_config.as_mut() {
            config.set_fast_flags(&self.flags);
            let result = config.save();
            self.report_result(result, "Saved to Sober");
            return;
        }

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

        self.flags.insert(key, crate::views::settings::flags::parse_flag_value(self.flag_value.trim()));
        self.flag_key.clear();
        self.flag_value.clear();
        self.save_flags();
    }
}
