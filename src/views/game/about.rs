use egui::{Id, Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::GameInfo;
use crate::ui::format;
use crate::ui::kit::{self, ACCENT, BASE_FONT_SIZE, LINE, MUTED, TEXT, text_style};
use crate::views::parts;
use super::PageBounds;

const DESCRIPTION_ROWS: usize = 8;

pub(super) fn draw_about(app: &mut App, ui: &Ui, bounds: &PageBounds, y: f32, gallery_width: f32) -> f32 {
    let (info, more) = match app.game_page.as_ref() {
        Some(page) => (page.info.clone(), page.description_expanded),
        None => return 0.0,
    };
    let info = match info {
        Some(index) => index,
        None => return 0.0,
    };

    let painter = ui.painter();
    kit::draw_panel_title(painter, pos2(bounds.left, y), "About this game");
    let top = y + kit::line_height_for(15.0) + 10.0;
    let style = text_style(BASE_FONT_SIZE, 400, kit::rgba(200, 208, 205, 1.0));
    let text = match info.description.trim() {
        "" => "The creator didn't write a description.",
        description => description,
    };
    let rows = match more {
        true => usize::MAX,
        false => DESCRIPTION_ROWS,
    };
    let galley = kit::galley_rows(ui.ctx(), text, &style, gallery_width, rows);
    let clipped = !more && kit::galley_wrap(ui.ctx(), text, &style, gallery_width).rows.len() > DESCRIPTION_ROWS;
    let height = galley.rows.len() as f32 * style.line_height();
    kit::draw_galley(painter, pos2(bounds.left, top), galley, &style);

    let mut left_height = top + height - y;
    if clipped || more {
        left_height += draw_show_more(app, ui, pos2(bounds.left, top + height + 8.0), more) + 8.0;
    }

    let side = Rect::from_min_size(pos2(bounds.left + gallery_width + 28.0, y), vec2(bounds.right - bounds.left - gallery_width - 28.0, 0.0));

    left_height.max(draw_details(ui, side, &info))
}

fn draw_show_more(app: &mut App, ui: &Ui, position: Pos2, more: bool) -> f32 {
    let label = match more {
        true => "Show less",
        false => "Show more",
    };
    let style = text_style(13.0, 600, ACCENT);
    let rect = Rect::from_min_size(position, vec2(kit::text_width(ui.ctx(), label, &style), style.line_height()));
    kit::draw_text(ui.painter(), position, label, &style);
    if kit::interact_rect(ui, Id::new("descMore"), rect).clicked() {
        if let Some(page) = app.game_page.as_mut() {
            page.description_expanded = !more;
        }
    }

    style.line_height()
}

fn draw_details(ui: &Ui, side: Rect, info: &GameInfo) -> f32 {
    let today = format::today();
    let rows = [
        ("Created", format::format_date(&info.created)),
        ("Updated", format::time_ago(&info.updated, today)),
        ("Genre", or_fallback(&info.genre, "All genres")),
        ("Server size", format!("{} players", info.max_players)),
        ("Creator", or_fallback(&info.game.creator, "Unknown")),
    ];
    let row_height = 40.0;
    let rect = Rect::from_min_size(side.min, vec2(side.width(), 20.0 + rows.len() as f32 * row_height));
    parts::draw_card(ui, rect);

    let painter = ui.painter();
    let label = text_style(13.0, 400, MUTED);
    let value_style = text_style(13.0, 600, TEXT);
    for (index, (key, value)) in rows.iter().enumerate() {
        let middle = rect.top() + 10.0 + index as f32 * row_height + row_height / 2.0;
        kit::draw_text_centered_vertically(painter, rect.left() + 18.0, middle, key, &label);
        kit::draw_text_right_aligned(painter, rect.right() - 18.0, middle - value_style.line_height() / 2.0, value, &value_style);
        if index + 1 < rows.len() {
            kit::draw_divider(painter, middle + row_height / 2.0, rect.left() + 18.0, rect.right() - 18.0, LINE);
        }
    }

    rect.height()
}

fn or_fallback(value: &str, fallback: &str) -> String {
    match value.is_empty() {
        true => fallback.to_string(),
        false => value.to_string(),
    }
}
