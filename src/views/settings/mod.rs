mod accounts;
pub mod flags;
mod runtime;

use egui::{Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::client::Os;
use crate::ui::kit::{self, BASE_FONT_SIZE, DIM, TEXT, text_style};
use crate::ui::scroll::ScrollArea;
use crate::views::parts;
use self::accounts::draw_accounts_panel;
use self::flags::draw_flags_panel;
use self::runtime::{draw_client_panel, draw_launcher_panel, draw_sober_panel};
use super::{PageBounds, draw_page_header, is_narrow, page_bounds};

const PADDING_X: f32 = 18.0;

const PADDING_Y: f32 = 16.0;

type SettingsPanel = fn(&mut App, &mut Ui, Pos2, f32) -> f32;

pub fn draw(app: &mut App, ui: &mut Ui, main: Rect, area: &ScrollArea) -> f32 {
    let bounds = page_bounds(main, area.width);
    let top = main.top() - area.offset + 28.0;
    let header_height = draw_page_header(ui, &bounds, top, "Settings", "How Roblox runs on this machine, and how Rift behaves.");
    let grid_top = top + header_height + 20.0;

    let runtime: SettingsPanel = match app.os {
        Os::Linux => draw_sober_panel,
        _ => draw_client_panel,
    };
    let left: Vec<SettingsPanel> = vec![runtime, draw_launcher_panel];
    let right: Vec<SettingsPanel> = vec![draw_accounts_panel, draw_flags_panel];

    let height = match is_narrow(ui.ctx()) {
        true => draw_column(app, ui, &bounds, grid_top, bounds.right - bounds.left, &[left, right].concat()),
        false => draw_columns(app, ui, &bounds, grid_top, &left, &right),
    };

    grid_top + height + 36.0 - (main.top() - area.offset)
}

fn draw_columns(app: &mut App, ui: &mut Ui, bounds: &PageBounds, top: f32, left: &[SettingsPanel], right: &[SettingsPanel]) -> f32 {
    let width = (bounds.right - bounds.left - 14.0) / 2.0;
    let left_height = draw_column(app, ui, bounds, top, width, left);
    let shifted = PageBounds { left: bounds.left + width + 14.0, right: bounds.right };
    let right_height = draw_column(app, ui, &shifted, top, width, right);

    left_height.max(right_height)
}

pub fn draw_column(app: &mut App, ui: &mut Ui, bounds: &PageBounds, top: f32, width: f32, list: &[SettingsPanel]) -> f32 {
    let mut y = top;
    for panel in list {
        let slot = parts::reserve_panel_slot(ui);
        let inner = panel(app, ui, pos2(bounds.left + 1.0 + PADDING_X, y + 1.0 + PADDING_Y), width - 2.0 - PADDING_X * 2.0);
        let rect = Rect::from_min_size(pos2(bounds.left, y), vec2(width, inner + PADDING_Y * 2.0 + 2.0));
        parts::fill_panel(ui, slot, rect);
        y = rect.bottom() + 14.0;
    }

    y - 14.0 - top
}

fn draw_section_title(ui: &Ui, position: Pos2, label: &str) -> f32 {
    kit::draw_panel_title(ui.painter(), position, label);

    kit::line_height_for(15.0) + 14.0
}

pub fn draw_status_row(ui: &Ui, position: Pos2, width: f32, name: &str, subtitle: &str, ok: bool) -> f32 {
    let painter = ui.painter();
    let height = 44.0;
    let picture = Rect::from_min_size(position, vec2(height, height));
    parts::draw_runtime_icon(painter, picture.center(), height / 2.0, ok);

    let left = picture.right() + 12.0;
    let top = picture.center().y - (kit::line_height_for(BASE_FONT_SIZE) + kit::line_height_for(12.0)) / 2.0;
    kit::draw_text_clipped(painter, pos2(left, top), name, &text_style(BASE_FONT_SIZE, 600, TEXT), width - 56.0);
    kit::draw_text_clipped(painter, pos2(left, top + kit::line_height_for(BASE_FONT_SIZE)), subtitle, &text_style(12.0, 400, DIM), width - 56.0);

    height
}
