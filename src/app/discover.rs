use anyhow::Result;

use crate::App;
use crate::app::Message;
use crate::roblox::games::{self, Game};
use crate::roblox::links;

impl App {
    pub fn join_from_input(&mut self) {
        match links::place_id(&self.join_text) {
            Some(place) => {
                self.join_text.clear();
                self.spawn(move || Message::PlaceResolved(games::resolve_place(place)));
            }
            None => self.show_toast("That doesn't look like a game link or ID", false),
        }
    }

    pub fn run_search(&mut self) {
        let query = self.query.trim().to_string();
        if query.is_empty() {
            self.search_results = None;
            return;
        }

        self.searching = true;
        self.spawn(move || {
            let result = games::search_games(&query);

            Message::SearchResults(query, result)
        });
    }

    pub(crate) fn on_search_results(&mut self, query: String, result: Result<Vec<Game>>) {
        self.searching = false;
        match result {
            Ok(games) => self.search_results = Some((query, games)),
            Err(error) => self.show_toast(format!("Search failed: {error}"), false),
        }
    }
}
