use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;

use crate::App;
use crate::app::Message;
use crate::app::store::Installed;
use crate::client::install::SharedProgress;
use crate::client::{self, Os, linux};
use crate::roblox::auth;
use crate::roblox::friends::Friend;
use crate::roblox::games::Game;
use crate::roblox::links::{self, Target};
use crate::roblox::share::{self, ShareLink};
use crate::views::View;

pub enum Launch {
    App,
    Link(String),
    Share(ShareLink),
    Join(Target),
}

impl App {
    pub fn refresh_linux(&self) {
        if self.os == Os::Linux {
            self.spawn(|| Message::LinuxStatus(linux::detect_status()));
        }
    }

    pub fn play(&mut self, game: Option<Game>) {
        let request = match &game {
            Some(game) => Launch::Join(Target::Place(game.place)),
            None => Launch::App,
        };
        if let Some(game) = game {
            self.store.edit(|store| store.remember_recent(game));
        }

        self.launch(request);
    }

    pub fn join_server(&mut self, game: &Game, server: &str) {
        self.store.edit(|store| store.remember_recent(game.clone()));
        self.launch(Launch::Join(Target::Server(game.place, server.to_string())));
    }

    pub fn join_private_server(&mut self, game: Game, place: u64, code: String) {
        self.store.edit(|store| store.remember_recent(game));
        self.launch(Launch::Join(Target::Private(place, code)));
    }

    pub fn join_friend(&mut self, friend: &Friend) {
        let target = match (friend.place_id, &friend.server_id) {
            (Some(place), Some(id)) => Target::Server(place, id.clone()),
            (Some(place), None) => Target::Place(place),
            _ => {
                self.show_toast(format!("{} hides which game they're in", friend.display_name), false);
                return;
            }
        };

        self.launch(Launch::Join(target));
    }

    pub fn launch(&mut self, request: Launch) {
        if self.is_busy() {
            return;
        }

        if self.os == Os::Linux {
            self.launch_linux(request);
            return;
        }

        let progress = SharedProgress::default();
        self.install_progress = Some(progress.clone());

        let os = self.os;
        let store = self.store.clone();
        let cookie = self.accounts.cookie();
        self.spawn(move || {
            let result = client::ensure_client(os, &store, false, &progress).and_then(|installed| {
                let link = launch_link_for(request, cookie)?;
                client::launch(os, Some(&installed.upload), link.as_deref()).map(|_| installed)
            });

            Message::ClientReady(result, true)
        });
    }

    fn launch_linux(&mut self, request: Launch) {
        let ready = self.linux_status.as_ref().map(linux::require_sober);
        if let Some(Err(error)) = ready {
            self.show_toast(error.to_string(), false);
            self.navigate_to(View::Settings);
            return;
        }

        self.spawn(move || {
            let link = launch_link_for(request, None);

            Message::Launched(link.and_then(|link| linux::launch_sober(link.as_deref())))
        });
    }

    pub fn reinstall(&mut self) {
        if self.is_busy() {
            return;
        }

        let progress = SharedProgress::default();
        self.install_progress = Some(progress.clone());

        let os = self.os;
        let store = self.store.clone();
        self.spawn(move || Message::ClientReady(client::ensure_client(os, &store, true, &progress), false));
    }

    pub fn run_flatpak_task(&mut self, name: &'static str, app: &'static str, update: bool) {
        if self.is_busy() {
            return;
        }

        let progress = SharedProgress::default();
        crate::client::install::set_label(&progress, format!("Getting {name} from Flathub"));
        self.install_progress = Some(progress);

        self.spawn(move || {
            if update {
                return Message::FlatpakFinished(name, linux::update_app(app));
            }

            Message::FlatpakFinished(name, linux::install_app(app))
        });
    }

    pub(crate) fn on_client_ready(&mut self, result: Result<Installed>, launched: bool) {
        self.install_progress = None;
        let installed = match result {
            Ok(installed) => installed,
            Err(error) => {
                self.exit_after_launch = false;
                self.show_toast(error.to_string(), false);
                return;
            }
        };

        self.show_toast(format!("Roblox {} is ready", installed.version), true);
        self.store.edit(|store| store.installed = Some(installed));

        if launched {
            self.on_launched(Ok(()));
        }
    }

    pub(crate) fn on_launched(&mut self, result: Result<()>) {
        if let Err(error) = result {
            self.exit_after_launch = false;
            self.show_toast(error.to_string(), false);
            return;
        }

        if self.store.close_on_launch || self.exit_after_launch {
            self.context.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn launch_link_for(request: Launch, cookie: Option<String>) -> Result<Option<String>> {
    let target = match request {
        Launch::App => return Ok(None),
        Launch::Link(link) => return Ok(Some(link)),
        Launch::Share(shared) => match &cookie {
            Some(cookie) => share::resolve(cookie, &shared)?,
            None => return Ok(Some(share::deep_link(&shared))),
        },
        Launch::Join(target) => target,
    };
    let cookie = match cookie {
        Some(cookie) => cookie,
        None => return Ok(Some(links::deep_link(&target))),
    };

    let ticket = auth::fetch_auth_ticket(&cookie)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |duration| duration.as_millis());
    let tracker = fastrand::u64(1_000_000_000..9_999_999_999);

    Ok(Some(links::player_link(&ticket, &target, now, tracker)))
}
