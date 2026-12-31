use egui::{Id, Pos2, Ui, pos2};

use crate::App;
use crate::client::linux;
use crate::ui::kit::{self, ButtonKind, DIM, button, text_style};
use crate::views::parts::{draw_toggle_row, draw_wrapped_text};
use crate::views::settings::{draw_section_title, draw_status_row};

const SOBER_TOGGLES: &[(&str, &str, &str)] = &[
    ("discord_rpc_enabled", "Discord activity", "Show what you're playing on your Discord profile"),
    ("enable_gamemode", "GameMode", "Ask Feral GameMode for extra performance while playing"),
    ("use_opengl", "OpenGL renderer", "Use OpenGL instead of Vulkan, try it if games look broken"),
    ("close_on_leave", "Close on leave", "Quit Sober when you leave a game"),
    ("server_location_indicator_enabled", "Server location", "Show which region the server you joined is in"),
    ("enable_hidpi", "HiDPI", "Render at full resolution on high density screens"),
    ("allow_gamepad_permission", "Controllers", "Let games read your gamepad"),
];

pub(super) fn draw_sober_panel(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let mut y = position.y + draw_section_title(ui, position, "Sober");
    let status = app.linux_status.clone().unwrap_or_default();

    if !status.flatpak_installed && app.linux_status.is_some() {
        let message = "Sober ships as a Flatpak. Install flatpak with your package manager, then reopen Rift.";
        return y + draw_wrapped_text(ui, pos2(position.x, y), width, message, &text_style(12.5, 400, DIM)) - position.y;
    }

    let version = match status.sober_version {
        Some(version) => version,
        None => return y + draw_sober_missing(app, ui, pos2(position.x, y), width) - position.y,
    };

    y += draw_status_row(ui, pos2(position.x, y), width, &format!("Sober {version}"), "Native Roblox runtime from the Vinegar team", true) + 14.0;
    let (update, button_rect) = kit::draw_button(ui, Id::new("soberUpdate"), pos2(position.x, y), &button(ButtonKind::Ghost, "Update").small().icon("download"));
    if update.clicked() {
        app.run_flatpak_task("Sober", linux::SOBER, true);
    }

    let own = button(ButtonKind::Ghost, "Sober's own settings").small().icon("external");
    let (open, _) = kit::draw_button(ui, Id::new("soberOwn"), pos2(button_rect.right() + 8.0, y), &own);
    if open.clicked() {
        let result = linux::open_sober_settings();
        app.report_result(result, "Opening Sober settings");
    }

    y = button_rect.bottom() + 6.0;
    y = draw_sober_toggles(app, ui, pos2(position.x, y), width);

    y - position.y
}

fn draw_sober_missing(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let message = "Sober plays Roblox natively on Linux. Rift installs it from Flathub for you, no terminal needed.";
    let height = draw_wrapped_text(ui, position, width, message, &text_style(12.5, 400, DIM)) + 14.0;
    let install_button = button(ButtonKind::Accent, "Install Sober").icon("download");
    let (install, button_rect) = kit::draw_button(ui, Id::new("soberInstall"), pos2(position.x, position.y + height), &install_button);
    if install.clicked() {
        app.run_flatpak_task("Sober", linux::SOBER, false);
    }

    button_rect.bottom() - position.y
}

fn draw_sober_toggles(app: &mut App, ui: &Ui, position: Pos2, width: f32) -> f32 {
    let mut config = match app.sober_config.clone() {
        Some(config) => config,
        None => return position.y,
    };
    let mut y = position.y;
    let mut toggled = None;

    for (key, name, description) in SOBER_TOGGLES {
        let enabled = match config.toggle_state(key) {
            Some(enabled) => enabled,
            None => continue,
        };

        if draw_toggle_row(ui, pos2(position.x, y), width, (key, name, description, enabled), &mut y) {
            toggled = Some((key, !enabled));
        }
    }

    if let Some((key, enabled)) = toggled {
        let result = config.edit(|latest| latest.set_toggle(key, enabled));
        app.flags = config.fast_flags();
        app.sober_config = Some(config);
        app.report_result(result, "Saved to Sober");
    }

    y
}

pub(super) fn draw_client_panel(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let mut y = position.y + draw_section_title(ui, position, "Roblox");
    let (name, ok) = app.status_line();
    y += draw_status_row(ui, pos2(position.x, y), width, &name, "Official client, checked for updates every launch", ok) + 14.0;

    let reinstall_button = button(ButtonKind::Ghost, "Reinstall").small().icon("download").disabled(app.is_busy());
    let (reinstall, button_rect) = kit::draw_button(ui, Id::new("clientReinstall"), pos2(position.x, y), &reinstall_button);
    if reinstall.clicked() && !app.is_busy() {
        app.reinstall();
    }

    button_rect.bottom() - position.y
}

pub(super) fn draw_launcher_panel(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let mut y = position.y + draw_section_title(ui, position, "Launcher");
    let close = ("setClose", "Close Rift after launching", "Get out of the way once Roblox starts", app.store.close_on_launch);
    if draw_toggle_row(ui, pos2(position.x, y), width, close, &mut y) {
        let close = !app.store.close_on_launch;
        app.store.edit(|store| store.close_on_launch = close);
    }

    y - position.y
}
