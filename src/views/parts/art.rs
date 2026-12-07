use egui::epaint::RectShape;
use egui::{Painter, Pos2, Rect, pos2, vec2};

use crate::App;
use crate::roblox::games::Game;
use crate::ui::format::compact_count;
use crate::ui::images::Art;
use crate::ui::kit::{self, ACCENT, DIM, MUTED, SURFACE_3, text_style};

pub fn draw_avatar(app: &mut App, painter: &Painter, center: Pos2, radius: f32, user: u64, name: &str) {
    let rect = Rect::from_center_size(center, vec2(radius * 2.0, radius * 2.0));
    let round = egui::CornerRadius::same(radius.round() as u8);
    painter.rect_filled(rect, round, SURFACE_3);
    match app.images.texture_for(Art::Avatar, user).map(|texture| texture.id()) {
        Some(id) => {
            painter.add(RectShape::filled(rect, round, kit::WHITE).with_texture(id, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))));
        }
        None => {
            let letter = name.chars().next().unwrap_or('?').to_uppercase().to_string();
            kit::draw_text_centered(painter, center, &letter, &text_style(radius * 0.9, 700, MUTED));
        }
    }
}

pub fn draw_game_art(app: &mut App, painter: &Painter, rect: Rect, radius: impl Into<egui::CornerRadius>, game: &Game, kind: Art) {
    let radius = radius.into();
    let texture = app.images.texture_for(kind, game.universe).map(|handle| (handle.id(), handle.size()));
    let (id, size) = match texture {
        Some(found) => found,
        None => return draw_art_placeholder(painter, rect, radius, &game.name, kind),
    };

    let uv = kit::cover_uv_rect([size[0] as u32, size[1] as u32], rect.size());
    painter.add(RectShape::filled(rect, radius, kit::WHITE).with_texture(id, uv));
}

fn draw_art_placeholder(painter: &Painter, rect: Rect, radius: egui::CornerRadius, name: &str, kind: Art) {
    if let Art::Banner = kind {
        painter.rect_filled(rect, radius, kit::SURFACE_2);
        return;
    }

    painter.rect_filled(rect, radius, SURFACE_3);
    let letter = name.chars().find(|character| character.is_alphanumeric()).unwrap_or('?').to_uppercase().to_string();
    let size = (rect.height() * 0.42).clamp(11.0, 32.0);
    kit::draw_text_centered(painter, rect.center(), &letter, &text_style(size, 600, DIM));
}

pub fn draw_player_count(painter: &Painter, position: Pos2, count: u64, style: &kit::Style, max_width: f32) -> f32 {
    let middle = position.y + style.line_height() / 2.0;
    painter.circle_filled(pos2(position.x + 3.0, middle), 2.5, kit::OK);
    let label = format!("{} playing", compact_count(count));

    11.0 + kit::draw_text_clipped(painter, pos2(position.x + 11.0, position.y), &label, style, max_width - 11.0)
}

pub fn draw_runtime_icon(painter: &Painter, center: Pos2, radius: f32, ready: bool) {
    let tone = match ready {
        true => ACCENT,
        false => kit::WARNING,
    };
    painter.circle_filled(center, radius, kit::with_alpha(tone, 0.14));
    kit::draw_icon(painter, "layers", center, radius * 0.85, tone);
}
