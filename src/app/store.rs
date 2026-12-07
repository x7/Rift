use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::roblox::games::Game;

const MAX_RECENT: usize = 12;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Installed {
    pub upload: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub recent: Vec<Game>,
    pub favorites: Vec<Game>,
    #[serde(alias = "fflags")]
    pub fast_flags: BTreeMap<String, Value>,
    pub installed: Option<Installed>,
    pub close_on_launch: bool,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            recent: Vec::new(),
            favorites: Vec::new(),
            fast_flags: BTreeMap::new(),
            installed: None,
            close_on_launch: true,
        }
    }
}

pub fn data_directory() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);

    base.join("Rift")
}

pub fn versions_directory() -> PathBuf {
    data_directory().join("Versions")
}

pub fn downloads_directory() -> PathBuf {
    data_directory().join("Downloads")
}

fn store_file() -> PathBuf {
    data_directory().join("rift.json")
}

impl Store {
    pub fn load() -> Self {
        fs::read_to_string(store_file())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = store_file();
        let temp_path = path.with_extension("json.tmp");
        let _ = fs::create_dir_all(data_directory());

        if fs::write(&temp_path, serde_json::to_string_pretty(self).unwrap_or_default()).is_ok() {
            let _ = fs::rename(&temp_path, &path);
        }
    }

    pub fn remember_recent(&mut self, game: Game) {
        self.recent.retain(|recent_game| recent_game.universe != game.universe);
        self.recent.insert(0, game);
        self.recent.truncate(MAX_RECENT);
    }

    pub fn is_favorite(&self, universe: u64) -> bool {
        self.favorites.iter().any(|favorite| favorite.universe == universe)
    }

    pub fn toggle_favorite(&mut self, game: &Game) {
        if self.is_favorite(game.universe) {
            self.favorites.retain(|favorite| favorite.universe != game.universe);
            return;
        }

        self.favorites.push(game.clone());
    }
}
