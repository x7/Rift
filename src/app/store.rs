use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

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
        let mut store = Self::default();
        store.reload();

        store
    }

    pub fn reload(&mut self) {
        self.reload_from(&store_file());
    }

    pub fn edit(&mut self, change: impl FnOnce(&mut Self)) {
        self.edit_at(&store_file(), change);
    }

    fn reload_from(&mut self, path: &Path) {
        let latest = fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok());
        if let Some(latest) = latest {
            *self = latest;
        }
    }

    fn edit_at(&mut self, path: &Path, change: impl FnOnce(&mut Self)) {
        self.reload_from(path);
        change(self);
        self.save_to(path);
    }

    fn save_to(&self, path: &Path) {
        let temp_path = path.with_extension("json.tmp");
        let _ = fs::create_dir_all(path.parent().unwrap_or(path));

        if fs::write(&temp_path, serde_json::to_string_pretty(self).unwrap_or_default()).is_ok() {
            let _ = fs::rename(&temp_path, path);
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

    pub fn set_favorite(&mut self, game: &Game, favorite: bool) {
        if !favorite {
            self.favorites.retain(|favorite| favorite.universe != game.universe);
            return;
        }

        if !self.is_favorite(game.universe) {
            self.favorites.push(game.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(universe: u64) -> Game {
        Game { universe, place: universe, name: format!("Game {universe}"), ..Default::default() }
    }

    fn universes(games: &[Game]) -> Vec<u64> {
        games.iter().map(|game| game.universe).collect()
    }

    fn with_store_file(name: &str, test: impl FnOnce(&Path)) {
        let directory = std::env::temp_dir().join(format!("rift-{name}-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        test(&directory.join("rift.json"));
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn two_windows_keep_each_others_changes() {
        with_store_file("two-windows", |path| {
            let (mut first, mut second) = (Store::default(), Store::default());

            first.edit_at(path, |store| store.set_favorite(&game(1), true));
            first.edit_at(path, |store| store.close_on_launch = false);
            second.edit_at(path, |store| store.set_favorite(&game(2), true));
            second.edit_at(path, |store| store.remember_recent(game(3)));
            first.reload_from(path);

            for store in [&first, &second] {
                assert_eq!(universes(&store.favorites), [1, 2]);
                assert_eq!(universes(&store.recent), [3]);
                assert!(!store.close_on_launch);
            }

            second.edit_at(path, |store| store.set_favorite(&game(1), true));
            assert_eq!(universes(&second.favorites), [1, 2]);
        });
    }

    #[test]
    fn a_settings_file_that_cannot_be_read_keeps_what_the_window_has() {
        with_store_file("unreadable", |path| {
            let mut store = Store::default();
            store.set_favorite(&game(1), true);
            fs::write(path, "{ cut sho").unwrap();

            store.edit_at(path, |store| store.set_favorite(&game(2), true));
            assert_eq!(universes(&store.favorites), [1, 2]);

            let mut reopened = Store::default();
            reopened.reload_from(path);
            assert_eq!(universes(&reopened.favorites), [1, 2]);
        });
    }
}
