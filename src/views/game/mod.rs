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

pub struct GamePage {
    pub game: Game,
    pub info: Option<GameInfo>,
    pub error: Option<String>,
    pub screenshots: Vec<String>,
    pub screenshot_index: usize,
    pub tab: String,
    pub servers: Option<Vec<Server>>,
    pub server_cursor: Option<String>,
    pub loading_servers: bool,
    pub passes: Option<Vec<Pass>>,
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
            servers: None,
            server_cursor: None,
            loading_servers: false,
            passes: None,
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
            Some(page) if !page.loading_servers => page,
            _ => return,
        };

        page.loading_servers = true;
        let (universe, place) = (page.game.universe, page.game.place);
        let cursor = page.server_cursor.clone().filter(|_| more);
        self.spawn(move || Message::ServersLoaded(universe, more, games::fetch_servers(place, cursor.as_deref())));
    }

    pub fn on_servers_loaded(&mut self, universe: u64, more: bool, result: Result<(Vec<Server>, Option<String>)>) {
        let page = match self.game_page_for(universe) {
            Some(page) => page,
            None => return,
        };

        page.loading_servers = false;
        let (list, cursor) = match result {
            Ok(loaded) => loaded,
            Err(error) => {
                page.servers.get_or_insert_with(Vec::new);
                self.show_toast(format!("Couldn't list servers: {error}"), false);
                return;
            }
        };

        page.server_cursor = cursor;
        match (more, page.servers.as_mut()) {
            (true, Some(old)) => old.extend(list),
            _ => page.servers = Some(list),
        }
    }

    pub fn load_passes(&mut self) {
        let universe = match self.game_page.as_ref() {
            Some(page) => page.game.universe,
            None => return,
        };

        self.spawn(move || Message::PassesLoaded(universe, games::fetch_passes(universe)));
    }

    pub fn on_passes_loaded(&mut self, universe: u64, result: Result<Vec<Pass>>) {
        if let Some(page) = self.game_page_for(universe) {
            page.passes = Some(result.unwrap_or_default());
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
    let (need_servers, need_passes) = match page {
        Some(page) => {
            page.tab = tab.clone();
            (page.servers.is_none(), page.passes.is_none())
        }
        None => (false, false),
    };

    if tab == "servers" && need_servers {
        app.load_servers(false);
    }

    if tab == "store" && need_passes {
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
