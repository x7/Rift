use egui::{Id, Pos2, Rect, Ui, pos2};

use crate::App;
use crate::client::{self, Os, linux};
use crate::ui::kit::{self, ButtonKind, DIM, button, text_style};
use crate::ui::scroll::ScrollArea;
use crate::views::parts::draw_wrapped_text;
use super::settings::{draw_column, draw_status_row};
use super::{draw_page_header, page_bounds};

pub fn draw(app: &mut App, ui: &mut Ui, main: Rect, area: &ScrollArea) -> f32 {
    let bounds = page_bounds(main, area.width);
    let top = main.top() - area.offset + 28.0;
    let header_height = draw_page_header(ui, &bounds, top, "Studio", "Build, script and publish your own experiences.");
    let grid_top = top + header_height + 20.0;

    let width = (bounds.right - bounds.left).min(620.0);
    let height = draw_column(app, ui, &bounds, grid_top, width, &[draw_studio_panel]);

    grid_top + height + 36.0 - (main.top() - area.offset)
}

fn draw_studio_panel(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    kit::draw_panel_title(ui.painter(), position, "Roblox Studio");
    let mut y = position.y + kit::line_height_for(15.0) + 14.0;

    if app.os != Os::Linux {
        let message = "Rift opens the Studio you already have installed. Don't have it yet? Grab it from the Creator Hub.";
        y += draw_wrapped_text(ui, pos2(position.x, y), width, message, &text_style(12.5, 400, DIM)) + 14.0;
        return draw_studio_buttons(app, ui, pos2(position.x, y), "Get Studio") - position.y;
    }

    let vinegar = app.linux_status.as_ref().and_then(|status| status.vinegar_version.clone());
    let version = match vinegar {
        Some(version) => version,
        None => return y + draw_vinegar_missing(app, ui, pos2(position.x, y), width) - position.y,
    };

    y += draw_status_row(ui, pos2(position.x, y), width, &format!("Vinegar {version}"), "Runs the real Studio through a tuned Wine prefix", true) + 14.0;

    draw_studio_buttons(app, ui, pos2(position.x, y), "Update Vinegar") - position.y
}

fn draw_vinegar_missing(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let message = "Studio runs on Linux through Vinegar, from the same team as Sober. Rift installs it from Flathub.";
    let height = draw_wrapped_text(ui, position, width, message, &text_style(12.5, 400, DIM)) + 14.0;
    let install_button = button(ButtonKind::Accent, "Install Vinegar").icon("download");
    let (install, button_rect) = kit::draw_button(ui, Id::new("vinegarInstall"), pos2(position.x, position.y + height), &install_button);
    if install.clicked() {
        app.run_flatpak_task("Vinegar", linux::VINEGAR, false);
    }

    button_rect.bottom() - position.y
}

fn draw_studio_buttons(app: &mut App, ui: &Ui, position: Pos2, second: &str) -> f32 {
    let (open, button_rect) = kit::draw_button(ui, Id::new("studioOpen"), position, &button(ButtonKind::Accent, "Open Studio").icon("cube"));
    if open.clicked() {
        let result = client::open_studio(app.os);
        app.report_result(result, "Opening Studio");
    }

    let extra_button = button(ButtonKind::Ghost, second).icon("download");
    let (extra, _) = kit::draw_button(ui, Id::new("studioExtra"), pos2(button_rect.right() + 8.0, position.y), &extra_button);
    if extra.clicked() {
        run_secondary_action(app);
    }

    button_rect.bottom()
}

fn run_secondary_action(app: &mut App) {
    if app.os == Os::Linux {
        app.run_flatpak_task("Vinegar", linux::VINEGAR, true);
        return;
    }

    let _ = open::that_detached("https://create.roblox.com/");
}
