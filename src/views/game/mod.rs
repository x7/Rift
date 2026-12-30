mod about;
mod gallery;
mod servers;
mod store;
mod summary;

use anyhow::Result;
use egui::{Id, Rect, Ui, pos2, vec2};

use crate::App;
use crate::app::Message;
use crate::roblox::games::{self, Game, GameInfo, Pass, Server};
use crate::roblox::thumbnails;
use crate::ui::kit::{self, ButtonKind, LINE, button};
use crate::ui::scroll::{self, ScrollArea};
use crate::views::parts;
use self::about::draw_about;
use self::gallery::draw_gallery;
use self::servers::draw_servers;
use self::store::draw_store;
use self::summary::draw_summary;
use super::{PageBounds, View, page_bounds};

#[derive(Clone, Debug, Default)]
pub enum Passes {
    #[default]
    Unasked,
    Loading,
    Loaded(Vec<Pass>),
    Failed,
}

impl Passes {
    fn start(&mut self) -> bool {
        let needed = matches!(self, Self::Unasked | Self::Failed);
        if needed {
            *self = Self::Loading;
        }

        needed
    }

    fn finish(&mut self, result: Result<Vec<Pass>>) {
        match (result, &self) {
            (Ok(list), _) => *self = Self::Loaded(list),
            (Err(_), Self::Loaded(_)) => {}
            (Err(_), _) => *self = Self::Failed,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Servers {
    pub list: Option<Vec<Server>>,
    pub cursor: Option<String>,
    pub loading: bool,
    pub failed: bool,
}

impl Servers {
    fn start(&mut self) -> bool {
        if self.loading {
            return false;
        }

        self.loading = true;
        self.failed = false;

        true
    }

    fn finish(&mut self, more: bool, result: Result<(Vec<Server>, Option<String>)>) -> Result<()> {
        self.loading = false;
        self.failed = result.is_err();
        let (loaded, cursor) = result?;

        self.cursor = cursor;
        match (more, self.list.as_mut()) {
            (true, Some(old)) => old.extend(loaded),
            _ => self.list = Some(loaded),
        }

        Ok(())
    }
}

pub struct GamePage {
    pub game: Game,
    pub info: Option<GameInfo>,
    pub error: Option<String>,
    pub screenshots: Vec<String>,
    pub screenshot_index: usize,
    pub tab: String,
    pub servers: Servers,
    pub passes: Passes,
    pub description_expanded: bool,
    pub back_view: View,
}

impl App {
    pub fn open_game(&mut self, game: Game) {
        let back = match self.view {
            View::Game => self.game_page.as_ref().map_or(View::Home, |page| page.back_view),
            other => other,
        };
        let universe = game.universe;
        self.game_page = Some(GamePage {
            game,
            info: None,
            error: None,
            screenshots: Vec::new(),
            screenshot_index: 0,
            tab: "about".into(),
            servers: Servers::default(),
            passes: Passes::default(),
            description_expanded: false,
            back_view: back,
        });
        self.view_changed_at = self.context.input(|input| input.time);
        self.view = View::Game;
        scroll::reset_scroll(&self.context, Id::new("view").with(View::Game));

        self.spawn(move || Message::GameInfoLoaded(universe, games::fetch_game_info(universe)));
        self.spawn(move || Message::GalleryLoaded(universe, thumbnails::fetch_gallery_images(universe).unwrap_or_default()));
    }

    fn game_page_for(&mut self, universe: u64) -> Option<&mut GamePage> {
        self.game_page.as_mut().filter(|page| page.game.universe == universe)
    }

    pub fn on_game_info(&mut self, universe: u64, result: Result<GameInfo>) {
        let page = match self.game_page_for(universe) {
            Some(page) => page,
            None => return,
        };

        match result {
            Ok(info) => {
                page.game = info.game.clone();
                page.info = Some(info);
            }
            Err(error) => page.error = Some(error.to_string()),
        }
    }

    pub fn on_gallery_loaded(&mut self, universe: u64, shots: Vec<String>) {
        if let Some(page) = self.game_page_for(universe) {
            page.screenshots = shots;
        }
    }

    pub fn load_servers(&mut self, more: bool) {
        let page = match self.game_page.as_mut() {
            Some(page) => page,
            None => return,
        };

        if !page.servers.start() {
            return;
        }

        let (universe, place) = (page.game.universe, page.game.place);
        let cursor = page.servers.cursor.clone().filter(|_| more);
        self.spawn(move || Message::ServersLoaded(universe, more, games::fetch_servers(place, cursor.as_deref())));
    }

    pub fn on_servers_loaded(&mut self, universe: u64, more: bool, result: Result<(Vec<Server>, Option<String>)>) {
        let page = match self.game_page_for(universe) {
            Some(page) => page,
            None => return,
        };

        if let Err(error) = page.servers.finish(more, result) {
            self.show_toast(format!("Couldn't list servers: {error}"), false);
        }
    }

    pub fn load_passes(&mut self) {
        let page = match self.game_page.as_mut() {
            Some(page) => page,
            None => return,
        };

        if !page.passes.start() {
            return;
        }

        let universe = page.game.universe;
        self.spawn(move || Message::PassesLoaded(universe, games::fetch_passes(universe)));
    }

    pub fn on_passes_loaded(&mut self, universe: u64, result: Result<Vec<Pass>>) {
        if let Some(page) = self.game_page_for(universe) {
            page.passes.finish(result);
        }
    }
}

pub fn draw(app: &mut App, ui: &mut Ui, main: Rect, area: &ScrollArea) -> f32 {
    let bounds = page_bounds(main, area.width);
    let origin = main.top() - area.offset;
    let mut y = origin + 22.0;
    let game = match app.game_page.as_ref() {
        Some(page) => page.game.clone(),
        None => return 0.0,
    };

    let (back, _) = kit::draw_button(ui, Id::new("gameBack"), pos2(bounds.left, y), &button(ButtonKind::Ghost, "Back").small().icon("arrow-left"));
    if back.clicked() {
        let to = app.game_page.as_ref().map_or(View::Home, |page| page.back_view);
        app.navigate_to(to);
    }

    y += 28.0 + 18.0;
    let width = bounds.right - bounds.left;
    let gallery_width = (width * 0.6).floor();
    let left_height = draw_gallery(app, ui, Rect::from_min_size(pos2(bounds.left, y), vec2(gallery_width, (gallery_width * 9.0 / 16.0).round())), &game);
    let side = Rect::from_min_size(pos2(bounds.left + gallery_width + 28.0, y), vec2(width - gallery_width - 28.0, left_height));
    let right_height = draw_summary(app, ui, side, &game);

    y += left_height.max(right_height) + 30.0;
    y += draw_tabs(app, ui, &bounds, y) + 20.0;
    y += draw_tab_body(app, ui, &bounds, y, gallery_width);

    y + 40.0 - origin
}

fn draw_tabs(app: &mut App, ui: &Ui, bounds: &PageBounds, y: f32) -> f32 {
    let selected_tab = app.game_page.as_ref().map(|page| page.tab.clone()).unwrap_or_default();
    let items = [("about", "About"), ("servers", "Servers"), ("store", "Store")];
    let picked = parts::draw_pill_tabs(ui, Id::new("gameTabs"), pos2(bounds.left, y), &items, &selected_tab);
    kit::draw_divider(ui.painter(), y + 30.0 + 14.0, bounds.left, bounds.right, LINE);

    let tab = match picked {
        Some(picked_tab) => picked_tab,
        None => return 44.0,
    };

    let page = app.game_page.as_mut();
    let need_servers = match page {
        Some(page) => {
            page.tab = tab.clone();
            page.servers.list.is_none()
        }
        None => false,
    };

    if tab == "servers" && need_servers {
        app.load_servers(false);
    }

    if tab == "store" {
        app.load_passes();
    }

    44.0
}

fn draw_tab_body(app: &mut App, ui: &Ui, bounds: &PageBounds, y: f32, gallery_width: f32) -> f32 {
    let tab = app.game_page.as_ref().map(|page| page.tab.clone()).unwrap_or_default();

    match tab.as_str() {
        "servers" => draw_servers(app, ui, bounds, y),
        "store" => draw_store(app, ui, bounds, y),
        _ => draw_about(app, ui, bounds, y, gallery_width),
    }
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;

    use super::*;

    fn server(id: &str) -> Server {
        Server { id: id.into(), playing: 3, max_players: 10, ping: None, fps: None }
    }

    fn shown(servers: &Servers) -> Option<Vec<&str>> {
        servers.list.as_ref().map(|list| list.iter().map(|server| server.id.as_str()).collect())
    }

    #[test]
    fn servers_that_fail_to_load_are_not_an_empty_list() {
        let mut servers = Servers::default();
        assert!(servers.start());
        assert!(!servers.start());

        assert!(servers.finish(false, Err(anyhow!("http status: 429"))).is_err());
        assert_eq!(shown(&servers), None);
        assert!(servers.failed);

        assert!(servers.start());
        assert!(!servers.failed);
        servers.finish(false, Ok((Vec::new(), None))).unwrap();
        assert_eq!(shown(&servers), Some(Vec::new()));
        assert!(!servers.failed);
    }

    #[test]
    fn a_failed_reload_keeps_the_servers_already_listed() {
        let mut servers = Servers::default();
        servers.finish(false, Ok((vec![server("a")], Some("next".into())))).unwrap();

        assert!(servers.finish(true, Err(anyhow!("http status: 429"))).is_err());
        assert_eq!(shown(&servers), Some(vec!["a"]));
        assert_eq!(servers.cursor.as_deref(), Some("next"));

        servers.finish(true, Ok((vec![server("b")], None))).unwrap();
        assert_eq!(shown(&servers), Some(vec!["a", "b"]));

        servers.finish(false, Ok((vec![server("c")], None))).unwrap();
        assert_eq!(shown(&servers), Some(vec!["c"]));
    }

    #[test]
    fn passes_that_fail_to_load_are_not_an_empty_store() {
        let mut passes = Passes::default();
        assert!(passes.start());
        assert!(!passes.start());

        passes.finish(Err(anyhow!("http status: 429")));
        assert!(matches!(passes, Passes::Failed));

        assert!(passes.start());
        passes.finish(Ok(Vec::new()));
        assert!(matches!(&passes, Passes::Loaded(list) if list.is_empty()));
        assert!(!passes.start());
    }

    #[test]
    fn a_late_failure_keeps_the_passes_already_loaded() {
        let vip = Pass { id: 7, display_name: "VIP".into(), price: Some(100), is_for_sale: true };
        let mut passes = Passes::Loaded(vec![vip]);

        passes.finish(Err(anyhow!("http status: 429")));

        assert!(matches!(&passes, Passes::Loaded(list) if list.len() == 1));
    }
}
