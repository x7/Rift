use egui::{Id, Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::Pass;
use crate::ui::images::Art;
use crate::ui::kit::{self, ACCENT, ButtonKind, DIM, LINE, LINE_2, SURFACE, SURFACE_2, TEXT, button, text_style};
use super::{PageBounds, Passes};

const PASS_CARD_MIN_WIDTH: f32 = 230.0;

pub(super) fn draw_store(app: &mut App, ui: &Ui, bounds: &PageBounds, y: f32) -> f32 {
    let passes = app.game_page.as_ref().map(|page| page.passes.clone()).unwrap_or_default();
    let painter = ui.painter().clone();
    kit::draw_panel_title(&painter, pos2(bounds.left, y), "Passes");
    let top = y + kit::line_height_for(15.0) + 14.0;

    let passes = match passes {
        Passes::Loaded(loaded) => loaded,
        Passes::Unasked | Passes::Loading => {
            kit::draw_spinner(&painter, pos2(bounds.left + 10.0, top + 10.0), 18.0, ACCENT);
            return top + 24.0 - y;
        }
        Passes::Failed => {
            kit::draw_text(&painter, pos2(bounds.left, top), "Couldn't load this game's passes.", &text_style(13.0, 400, DIM));
            let retry_button = button(ButtonKind::Ghost, "Try again").small().icon("refresh");
            let (retry, retry_rect) = kit::draw_button(ui, Id::new("passesRetry"), pos2(bounds.left, top + kit::line_height_for(13.0) + 12.0), &retry_button);
            if retry.clicked() {
                app.load_passes();
            }

            return retry_rect.bottom() - y;
        }
    };

    if passes.is_empty() {
        kit::draw_text(&painter, pos2(bounds.left, top), "This game doesn't sell any passes.", &text_style(13.0, 400, DIM));
        return top + kit::line_height_for(13.0) - y;
    }

    let width = bounds.right - bounds.left;
    let columns = ((width + 12.0) / (PASS_CARD_MIN_WIDTH + 12.0)).floor().max(1.0) as usize;
    let card_width = (width - 12.0 * (columns as f32 - 1.0)) / columns as f32;
    for (index, pass) in passes.iter().enumerate() {
        let at = pos2(bounds.left + (index % columns) as f32 * (card_width + 12.0), top + (index / columns) as f32 * (76.0 + 12.0));
        draw_pass_card(app, ui, Rect::from_min_size(at, vec2(card_width, 76.0)), pass);
    }

    let rows = passes.len().div_ceil(columns) as f32;

    top + rows * 88.0 - 12.0 - y
}

fn draw_pass_card(app: &mut App, ui: &Ui, rect: Rect, pass: &Pass) {
    let response = kit::interact_rect(ui, Id::new("pass").with(pass.id), rect);
    let border = match response.hovered() {
        true => LINE_2,
        false => LINE,
    };
    let painter = ui.painter().clone();
    kit::round_rect(&painter, rect, kit::RADIUS_LARGE, SURFACE, Some(border));

    let picture = Rect::from_min_size(pos2(rect.left() + 12.0, rect.top() + 12.0), vec2(52.0, 52.0));
    match app.images.texture_for(Art::Pass, pass.id).map(|texture| texture.id()) {
        Some(id) => {
            painter.add(egui::epaint::RectShape::filled(picture, kit::RADIUS, kit::WHITE).with_texture(id, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))));
        }
        None => kit::round_rect(&painter, picture, kit::RADIUS, SURFACE_2, None),
    }

    let left = picture.right() + 12.0;
    let max_width = rect.right() - 14.0 - left;
    let name = text_style(13.5, 600, TEXT);
    let top = rect.center().y - (name.line_height() + kit::line_height_for(12.5)) / 2.0;
    kit::draw_text_clipped(&painter, pos2(left, top), &pass.display_name, &name, max_width);
    let (price, color) = match (pass.is_for_sale, pass.price) {
        (true, Some(price)) => (format!("R$ {price}"), ACCENT),
        _ => ("Off sale".to_string(), DIM),
    };
    kit::draw_text(&painter, pos2(left, top + name.line_height()), &price, &text_style(12.5, 700, color));

    if response.clicked() {
        let _ = open::that_detached(format!("https://www.roblox.com/game-pass/{}", pass.id));
    }
}
