use std::time::Duration;

use anyhow::Result;

use crate::App;
use crate::app::Message;
use crate::app::launch::Launch;
use crate::roblox::games::{self, Game, Sort};
use crate::roblox::{links, share};

const SORTS_RETRY_INTERVAL: f64 = 15.0;

#[derive(Default)]
pub struct Sorts {
    pub list: Option<Vec<Sort>>,
    retry_at: Option<f64>,
}

impl Sorts {
    fn finish(&mut self, result: Result<Vec<Sort>>, now: f64) -> Result<()> {
        self.retry_at = result.is_err().then_some(now + SORTS_RETRY_INTERVAL);
        let first_try = self.list.is_none();

        match result {
            Ok(sorts) => self.list = Some(sorts),
            Err(error) => {
                self.list = Some(Vec::new());
                if first_try {
                    return Err(error);
                }
            }
        }

        Ok(())
    }

    fn take_due_retry(&mut self, now: f64) -> bool {
        self.retry_at.take_if(|at| *at <= now).is_some()
    }
}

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
    pub(crate) fn fetch_sorts(&self) {
        self.spawn(|| Message::DiscoverSorts(games::fetch_discover_sorts()));
    }

    pub(crate) fn poll_sorts(&mut self) {
        let now = self.context.input(|input| input.time);
        if self.sorts.take_due_retry(now) {
            self.fetch_sorts();
        }

        if let Some(at) = self.sorts.retry_at {
            self.context.request_repaint_after(Duration::from_secs_f64(at - now));
        }
    }

    pub(crate) fn on_sorts_loaded(&mut self, result: Result<Vec<Sort>>) {
        let now = self.context.input(|input| input.time);
        if let Err(error) = self.sorts.finish(result, now) {
            self.show_toast(format!("Couldn't load games: {error}"), false);
        }
    }

    pub fn join_from_input(&mut self) {
        if let Some(shared) = share::pasted_share(&self.join_text) {
            self.join_text.clear();
            self.launch(Launch::Share(shared));
            return;
        }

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

    fn trending() -> Vec<Sort> {
        vec![Sort { title: "Trending".into(), games: found("Tower of Hell").unwrap() }]
    }

    #[test]
    fn game_lists_that_fail_to_load_are_asked_for_again() {
        let mut sorts = Sorts::default();

        assert!(sorts.finish(Err(anyhow::anyhow!("io: failed to lookup address")), 2.0).is_err());
        assert!(!sorts.take_due_retry(2.0));
        assert!(sorts.take_due_retry(2.0 + SORTS_RETRY_INTERVAL));
        assert!(!sorts.take_due_retry(3.0 + SORTS_RETRY_INTERVAL));

        assert!(sorts.finish(Err(anyhow::anyhow!("io: failed to lookup address")), 20.0).is_ok());
        assert!(sorts.take_due_retry(20.0 + SORTS_RETRY_INTERVAL));

        sorts.finish(Ok(trending()), 40.0).unwrap();
        assert_eq!(sorts.list.as_ref().map(Vec::len), Some(1));
        assert!(!sorts.take_due_retry(1000.0));
    }
}
