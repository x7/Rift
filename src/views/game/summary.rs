use egui::{Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::{Game, GameInfo};
use crate::ui::format::compact_count;
use crate::ui::kit::{self, ACCENT, DIM, LINE, MUTED, SURFACE, TEXT, text_style};
use crate::views::parts;

pub(super) fn draw_summary(app: &mut App, ui: &Ui, rect: Rect, game: &Game) -> f32 {
    let info = app.game_page.as_ref().and_then(|page| page.info.clone());
    let painter = ui.painter().clone();
    let mut y = rect.top();

    if let Some(genre) = info.as_ref().map(|info| info.genre.clone()).filter(|genre| !genre.is_empty()) {
        let style = text_style(11.5, 700, ACCENT).with_letter_spacing(0.02);
        let width = kit::text_width(ui.ctx(), &genre, &style) + 20.0;
        let tag = Rect::from_min_size(pos2(rect.left(), y), vec2(width, 24.0));
        kit::round_rect(&painter, tag, 12, kit::with_alpha(ACCENT, 0.12), None);
        kit::draw_text_centered(&painter, tag.center(), &genre, &style);
        y += 24.0 + 12.0;
    }

    let title = text_style(30.0, 800, TEXT).with_letter_spacing(-0.03).with_line_height(1.1);
    let title_galley = kit::galley_rows(ui.ctx(), &game.name, &title, rect.width(), 3);
    let title_height = title_galley.rows.len() as f32 * title.line_height();
    kit::draw_galley(&painter, pos2(rect.left(), y), title_galley, &title);
    y += title_height + 6.0;

    y += draw_creator(&painter, pos2(rect.left(), y), game, info.as_ref().is_some_and(|info| info.verified)) + 20.0;
    parts::draw_play_button(app, ui, pos2(rect.left(), y), game, rect.width());
    y += 44.0 + 12.0;
    parts::draw_game_buttons(app, ui, pos2(rect.left(), y), game);
    y += 44.0 + 22.0;

    let info = match info {
        Some(info) => info,
        None => return y + draw_loading(app, ui, pos2(rect.left(), y)) - rect.top(),
    };

    y += draw_likes(&painter, pos2(rect.left(), y), rect.width(), &info) + 18.0;
    y += draw_quick_stats(&painter, pos2(rect.left(), y), rect.width(), &info);

    y - rect.top()
}

fn draw_loading(app: &App, ui: &Ui, position: Pos2) -> f32 {
    let failed = app.game_page.as_ref().and_then(|page| page.error.clone());
    match failed {
        Some(error) => parts::draw_wrapped_text(ui, position, 300.0, &error, &text_style(12.5, 400, kit::ERROR)),
        None => {
            kit::draw_spinner(ui.painter(), position + vec2(10.0, 10.0), 18.0, ACCENT);
            20.0
        }
    }
}

fn draw_creator(painter: &egui::Painter, position: Pos2, game: &Game, verified: bool) -> f32 {
    let style = text_style(14.0, 500, MUTED);
    if game.creator.is_empty() {
        return 0.0;
    }

    let width = kit::draw_text(painter, position, "by ", &style);
    let name_width = kit::draw_text(painter, pos2(position.x + width, position.y), &game.creator, &text_style(14.0, 600, TEXT));
    if verified {
        let badge_center = pos2(position.x + width + name_width + 11.0, position.y + style.line_height() / 2.0);
        painter.circle_filled(badge_center, 7.0, ACCENT);
        kit::draw_icon_with_stroke(painter, "check", badge_center, 9.0, kit::ON_ACCENT, 3.0);
    }

    style.line_height()
}

fn draw_likes(painter: &egui::Painter, position: Pos2, width: f32, info: &GameInfo) -> f32 {
    let total = info.up_votes + info.down_votes;
    let ratio = match total {
        0 => 0.0,
        total => info.up_votes as f32 / total as f32,
    };

    let big = text_style(15.0, 700, TEXT);
    kit::draw_icon(painter, "thumbs-up", pos2(position.x + 8.0, position.y + big.line_height() / 2.0), 15.0, ACCENT);
    let percent_width = kit::draw_text(painter, pos2(position.x + 24.0, position.y), &format!("{}%", (ratio * 100.0).round()), &big);
    let subtitle = format!("{} likes · {} dislikes", compact_count(info.up_votes), compact_count(info.down_votes));
    let small = text_style(12.0, 400, DIM);
    kit::draw_text(painter, pos2(position.x + 24.0 + percent_width + 10.0, position.y + (big.line_height() - small.line_height()) / 2.0), &subtitle, &small);

    let track = Rect::from_min_size(pos2(position.x, position.y + big.line_height() + 8.0), vec2(width, 5.0));
    kit::draw_progress_track(painter, track, ratio, ACCENT);

    big.line_height() + 8.0 + 5.0
}

fn draw_stat_cell(painter: &egui::Painter, rect: Rect, icon: &'static str, label: &str, value: &str) {
    kit::round_rect(painter, rect, kit::RADIUS, SURFACE, Some(LINE));
    kit::draw_icon(painter, icon, pos2(rect.left() + 22.0, rect.center().y), 16.0, MUTED);
    let label_style = text_style(11.5, 500, DIM);
    let value_style = text_style(15.0, 700, TEXT);
    let top = rect.center().y - (label_style.line_height() + value_style.line_height()) / 2.0;
    kit::draw_text(painter, pos2(rect.left() + 42.0, top), label, &label_style);
    kit::draw_text_clipped(painter, pos2(rect.left() + 42.0, top + label_style.line_height()), value, &value_style, rect.width() - 52.0);
}

fn draw_quick_stats(painter: &egui::Painter, position: Pos2, width: f32, info: &GameInfo) -> f32 {
    let cells = [
        ("users", "Active", compact_count(info.game.players)),
        ("eye", "Visits", compact_count(info.visits)),
        ("heart", "Favorites", compact_count(info.favorites)),
        ("server", "Server size", info.max_players.to_string()),
    ];
    let cell_width = (width - 10.0) / 2.0;

    for (index, (icon, label, value)) in cells.iter().enumerate() {
        let at = pos2(position.x + (index % 2) as f32 * (cell_width + 10.0), position.y + (index / 2) as f32 * 64.0);
        draw_stat_cell(painter, Rect::from_min_size(at, vec2(cell_width, 54.0)), icon, label, value);
    }

    54.0 * 2.0 + 10.0
}
