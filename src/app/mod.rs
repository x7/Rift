mod discover;
mod flags;
mod launch;
pub mod store;

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use anyhow::Result;
use egui::{Context, TextureHandle, TextureOptions};
use serde_json::Value;

use crate::accounts::session::{FriendsList, Login};
use crate::accounts::{Account, Accounts};
use crate::client::install::SharedProgress;
use crate::client::linux::{SoberConfig, Status};
use crate::client::{self, Os};
use crate::roblox::auth::{CurrentUser, QuickLoginCode, QuickLoginStatus};
use crate::roblox::friends::Friend;
use crate::roblox::games::{self, Game, GameInfo, Pass, Server, Sort};
use crate::roblox::links::Target;
use crate::ui::images::Images;
use crate::ui::kit;
use crate::ui::toast::{self, Toast};
use crate::views::View;
use crate::views::game::GamePage;
use crate::{overlays, shell};
use self::discover::Search;
use self::launch::Launch;
use self::store::{Installed, Store};

pub enum Message {
    DiscoverSorts(Result<Vec<Sort>>),
    SearchResults(u64, String, Result<Vec<Game>>),
    PlaceResolved(Target, Result<Game>),
    ClientReady(Result<Installed>, bool),
    Launched(Result<()>),
    LinuxStatus(Status),
    FlatpakFinished(&'static str, Result<()>),
    LoginCode(Result<QuickLoginCode>),
    LoginStatus(Result<QuickLoginStatus>),
    SignedIn(Result<Account>),
    AccountRefreshed(u64, Result<(CurrentUser, Option<u64>)>),
    FriendsLoaded(u64, Result<Vec<Friend>>),
    GameInfoLoaded(u64, Result<GameInfo>),
    GalleryLoaded(u64, Vec<String>),
    ServersLoaded(u64, bool, Result<(Vec<Server>, Option<String>)>),
    PassesLoaded(u64, Result<Vec<Pass>>),
    Done,
}

pub struct App {
    pub os: Os,
    pub store: Store,
    pub images: Images,
    pub logo: TextureHandle,
    pub view: View,
    pub view_changed_at: f64,
    sender: Sender<Message>,
    receiver: Receiver<Message>,
    pub sorts: Option<Vec<Sort>>,
    pub selected_game: Option<Game>,
    pub discover_tab: String,
    pub query: String,
    pub search: Search,
    pub join_text: String,
    pub linux_status: Option<Status>,
    pub sober_config: Option<SoberConfig>,
    pub flags: BTreeMap<String, Value>,
    pub flag_key: String,
    pub flag_value: String,
    pub install_progress: Option<SharedProgress>,
    pub toasts: Vec<Toast>,
    pub accounts: Accounts,
    pub login: Option<Login>,
    pub menu_open: bool,
    pub menu_anchor: egui::Rect,
    pub friends: FriendsList,
    pub friends_loaded_at: f64,
    pub game_page: Option<GamePage>,
    pending_link: Option<String>,
    exit_after_launch: bool,
    pub context: Context,
}

impl App {
    pub fn new(creation_context: &eframe::CreationContext, pending: Option<String>) -> Self {
        let context = creation_context.egui_ctx.clone();
        kit::install_fonts(&context);
        context.set_theme(egui::Theme::Dark);
        context.style_mut(|style| style.visuals.selection.bg_fill = kit::accent_line());

        let (sender, receiver) = channel();
        let os = client::current_os();
        let store = Store::load();
        let flags = store.fast_flags.clone();

        let mut app = Self {
            os,
            images: Images::new(&context),
            logo: context.load_texture("logo", kit::render_logo(64), TextureOptions::LINEAR),
            store,
            view: View::Home,
            view_changed_at: 0.0,
            sender,
            receiver,
            sorts: None,
            selected_game: None,
            discover_tab: "all".into(),
            query: String::new(),
            search: Search::default(),
            join_text: String::new(),
            linux_status: None,
            sober_config: None,
            flags,
            flag_key: String::new(),
            flag_value: String::new(),
            install_progress: None,
            toasts: Vec::new(),
            accounts: Accounts::load(),
            login: None,
            menu_open: false,
            menu_anchor: egui::Rect::NOTHING,
            friends: FriendsList::default(),
            friends_loaded_at: 0.0,
            game_page: None,
            exit_after_launch: pending.is_some(),
            pending_link: pending,
            context,
        };

        app.refresh_linux();
        app.reload_sober_config();
        app.spawn(|| Message::DiscoverSorts(games::fetch_discover_sorts()));
        app.refresh_account();

        app
    }

    pub fn spawn(&self, work: impl FnOnce() -> Message + Send + 'static) {
        let sender = self.sender.clone();
        let context = self.context.clone();

        thread::spawn(move || {
            let _ = sender.send(work());
            context.request_repaint();
        });
    }

    pub fn is_busy(&self) -> bool {
        self.install_progress.is_some()
    }

    pub fn report_result(&mut self, result: Result<()>, ok: &str) {
        match result {
            Ok(()) => self.show_toast(ok, true),
            Err(error) => self.show_toast(error.to_string(), false),
        }
    }

    fn handle_message(&mut self, message: Message) {
        match message {
            Message::DiscoverSorts(Ok(sorts)) => self.sorts = Some(sorts),
            Message::DiscoverSorts(Err(error)) => {
                self.sorts = Some(Vec::new());
                self.show_toast(format!("Couldn't load games: {error}"), false);
            }
            Message::SearchResults(id, query, result) => self.on_search_results(id, query, result),
            Message::PlaceResolved(Target::Private(place, code), Ok(game)) => self.join_private_server(game, place, code),
            Message::PlaceResolved(_, Ok(game)) => self.play(Some(game)),
            Message::PlaceResolved(_, Err(error)) => self.show_toast(error.to_string(), false),
            Message::ClientReady(result, launched) => self.on_client_ready(result, launched),
            Message::Launched(result) => self.on_launched(result),
            Message::LinuxStatus(status) => self.linux_status = Some(status),
            Message::FlatpakFinished(name, result) => {
                self.install_progress = None;
                self.report_result(result, &format!("{name} is ready"));
                self.reload_sober_config();
                self.refresh_linux();
            }
            Message::LoginCode(result) => self.on_login_code(result),
            Message::LoginStatus(result) => self.on_login_status(result),
            Message::SignedIn(result) => self.on_signed_in(result),
            Message::AccountRefreshed(id, result) => self.on_account_refreshed(id, result),
            Message::FriendsLoaded(id, result) => self.on_friends_loaded(id, result),
            Message::GameInfoLoaded(universe, result) => self.on_game_info(universe, result),
            Message::GalleryLoaded(universe, shots) => self.on_gallery_loaded(universe, shots),
            Message::ServersLoaded(universe, more, result) => self.on_servers_loaded(universe, more, result),
            Message::PassesLoaded(universe, result) => self.on_passes_loaded(universe, result),
            Message::Done => {}
        }
    }

    pub fn status_line(&self) -> (String, bool) {
        if self.os != Os::Linux {
            let text = self.store.installed.as_ref().map(|installed| format!("Roblox {}", installed.version));

            return text.map_or(("Installs on first play".into(), false), |text| (text, true));
        }

        let sober = self.linux_status.as_ref().and_then(|status| status.sober_version.clone());

        sober.map_or(("Sober not installed".into(), false), |version| (format!("Sober {version}"), true))
    }

    pub fn featured_game(&self) -> Option<Game> {
        let trending = self.sorts.iter().flatten().flat_map(|sort| sort.games.first()).next();

        self.selected_game.as_ref().or(self.store.recent.first()).or(trending).cloned()
    }
}

impl eframe::App for App {
    fn update(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        while let Ok(message) = self.receiver.try_recv() {
            self.handle_message(message);
        }

        if context.input(|input| input.events.contains(&egui::Event::WindowFocused(true))) {
            self.reload_sober_config();
        }

        if let Some(link) = self.pending_link.take() {
            self.launch(Launch::Link(link));
        }

        self.poll_login();
        self.poll_friends();

        self.images.poll(context);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(kit::BACKGROUND)).show(context, |ui| shell::draw(self, ui));
        overlays::draw(self, context);
        toast::draw(self, context);
        shell::resize::handle_resize_edges(context);
    }
}
