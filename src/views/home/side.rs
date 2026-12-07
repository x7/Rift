use egui::{Id, Rect, Ui, pos2, vec2};

use crate::App;
use crate::client::Os;
use crate::ui::kit::{self, ButtonKind, DIM, LINE_2, MUTED, TEXT, button, text_style};
use crate::views::home::GAP;
use crate::views::parts;
use super::View;

pub(super) fn draw_join_card(app: &mut App, ui: &mut Ui, side: Rect) {
    let slot = parts::reserve_panel_slot(ui);
    let left = side.left() + 22.0;
    let width = side.width() - 44.0;
    let mut y = side.top() + 22.0;
    kit::draw_panel_title(ui.painter(), pos2(left, y), "Join by link");
    y += kit::line_height_for(15.0) + 4.0;
    y += parts::draw_wrapped_text(ui, pos2(left, y), width, "Paste a game link, a share link or a place ID.", &text_style(12.5, 400, DIM)) + 16.0;

    let field = Rect::from_min_size(pos2(left, y), vec2(width, 38.0));
    let join_field = kit::TextField { padding_left: 34.0, ..kit::text_field(&mut app.join_text, "roblox.com/games/…") };
    let response = kit::text_input(ui, Id::new("homeJoin"), field, join_field);
    kit::draw_icon(ui.painter(), "link", pos2(field.left() + 18.0, field.center().y), 14.0, DIM);

    let join_button = kit::Button { height: Some(38.0), ..button(ButtonKind::Accent, "Join game").icon("play") };
    let button_rect = Rect::from_min_size(pos2(left, field.bottom() + 10.0), vec2(width, 38.0));
    let join = kit::draw_button_in(ui, Id::new("homeJoinGo"), button_rect, &join_button);
    if join.clicked() || parts::enter_pressed(&response) {
        app.join_from_input();
    }

    let join_rect = Rect::from_min_max(side.min, pos2(side.right(), button_rect.bottom() + 22.0));
    parts::fill_panel(ui, slot, join_rect);
    let runtime_rect = Rect::from_min_max(pos2(side.left(), join_rect.bottom() + GAP), side.max);
    draw_runtime_card(app, ui, runtime_rect);
}

fn runtime_stats(app: &App) -> [(&'static str, String); 3] {
    let flags = match app.flags.len() {
        0 => "None".to_string(),
        count => format!("{count} active"),
    };
    let use_opengl = app.sober_config.as_ref().and_then(|config| config.toggle_state("use_opengl")).unwrap_or(false);
    let second = match (app.os, use_opengl) {
        (Os::Linux, true) => ("Renderer", "OpenGL".to_string()),
        (Os::Linux, false) => ("Renderer", "Vulkan".to_string()),
        _ => ("Updates", "Automatic".to_string()),
    };
    let after = match app.store.close_on_launch {
        true => "Close Rift",
        false => "Stay open",
    };

    [("Fast flags", flags), second, ("On launch", after.to_string())]
}

fn draw_runtime_card(app: &mut App, ui: &Ui, rect: Rect) {
    let response = kit::interact_rect(ui, Id::new("homeRuntime"), rect);
    let (fill, border) = match response.hovered() {
        true => (kit::SURFACE_2, LINE_2),
        false => (kit::SURFACE, kit::LINE),
    };
    let painter = ui.painter();
    kit::round_rect(painter, rect, kit::RADIUS_LARGE, fill, Some(border));

    let (name, ready) = app.status_line();
    let subtitle = match (app.os, ready) {
        (Os::Linux, true) => "Running through Sober",
        (Os::Linux, false) => "Needs setting up",
        (_, true) => "Official client",
        _ => "Downloads on first play",
    };

    let label = text_style(11.5, 500, DIM);
    let value = text_style(13.0, 600, TEXT);
    let stats_height = label.line_height() + value.line_height();
    let body_height = 36.0 + 14.0 + stats_height;
    let top = rect.top() + ((rect.height() - body_height) / 2.0).max(16.0);
    let left = rect.left() + 22.0;

    parts::draw_runtime_icon(painter, pos2(left + 18.0, top + 18.0), 18.0, ready);
    let text_x = left + 36.0 + 12.0;
    let max_width = rect.right() - 22.0 - 20.0 - text_x;
    let text_y = top + 18.0 - (kit::line_height_for(14.0) + kit::line_height_for(12.0)) / 2.0;
    kit::draw_text_clipped(painter, pos2(text_x, text_y), &name, &text_style(14.0, 700, TEXT), max_width);
    kit::draw_text_clipped(painter, pos2(text_x, text_y + kit::line_height_for(14.0)), subtitle, &text_style(12.0, 400, MUTED), max_width);
    kit::draw_icon(painter, "chevron-right", pos2(rect.right() - 26.0, top + 18.0), 15.0, DIM);

    let stats_y = top + 36.0 + 14.0;
    let column = (rect.width() - 44.0) / 3.0;
    for (index, (key, stat_value)) in runtime_stats(app).iter().enumerate() {
        let x = left + index as f32 * column;
        kit::draw_text(painter, pos2(x, stats_y), key, &label);
        kit::draw_text_clipped(painter, pos2(x, stats_y + label.line_height()), stat_value, &value, column - 8.0);
    }

    if response.clicked() {
        app.navigate_to(View::Settings);
    }
}
