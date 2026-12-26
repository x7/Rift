use anyhow::Result;

use crate::App;
use crate::app::Message;
use crate::roblox::games::{self, Game};
use crate::roblox::links;

#[derive(Default)]
pub struct Search {
    pub results: Option<(String, Vec<Game>)>,
    pending: Option<u64>,
    last_id: u64,
}

impl Search {
    pub fn searching(&self) -> bool {
        self.pending.is_some()
    }

    fn start(&mut self) -> u64 {
        self.last_id += 1;
        self.pending = Some(self.last_id);

        self.last_id
    }

    pub fn clear(&mut self) {
        self.pending = None;
        self.results = None;
    }

    fn finish(&mut self, id: u64, query: String, result: Result<Vec<Game>>) -> Result<()> {
        if self.pending != Some(id) {
            return Ok(());
        }

        self.pending = None;
        self.results = Some((query, result?));

        Ok(())
    }
}

impl App {
    pub fn join_from_input(&mut self) {
        match links::pasted_target(&self.join_text) {
            Some(target) => {
                self.join_text.clear();
                self.spawn(move || {
                    let result = games::resolve_place(target.place());

                    Message::PlaceResolved(target, result)
                });
            }
            None => self.show_toast("That doesn't look like a game link or ID", false),
        }
    }

    pub fn run_search(&mut self) {
        let query = self.query.trim().to_string();
        if query.is_empty() {
            self.search.clear();
            return;
        }

        let id = self.search.start();
        self.spawn(move || {
            let result = games::search_games(&query);

            Message::SearchResults(id, query, result)
        });
    }

    pub(crate) fn on_search_results(&mut self, id: u64, query: String, result: Result<Vec<Game>>) {
        if let Err(error) = self.search.finish(id, query, result) {
            self.show_toast(format!("Search failed: {error}"), false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(name: &str) -> Result<Vec<Game>> {
        Ok(vec![Game { name: name.into(), ..Default::default() }])
    }

    #[test]
    fn a_slow_older_search_cannot_replace_a_newer_one() {
        let mut search = Search::default();
        let older = search.start();
        let newer = search.start();

        search.finish(newer, "tower defense".into(), found("Tower Defense Simulator")).unwrap();
        search.finish(older, "tower".into(), found("Tower of Hell")).unwrap();

        assert_eq!(search.results.as_ref().map(|(query, _)| query.as_str()), Some("tower defense"));
        assert!(!search.searching());
    }

    #[test]
    fn leaving_a_search_drops_its_late_result() {
        let mut search = Search::default();
        let pending = search.start();
        search.clear();

        search.finish(pending, "obby".into(), found("Mega Obby")).unwrap();

        assert!(search.results.is_none());
        assert!(!search.searching());
    }
}
