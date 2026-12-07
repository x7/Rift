use egui::{Id, Pos2, Rect, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::Game;
use crate::ui::images::Art;
use crate::ui::kit::{self, ACCENT, DIM, LINE, TEXT, text_style};
use crate::views::parts::{draw_game_art, draw_player_count};

pub enum TileAction {
    Open,
    Play,
}

pub const TILE_GAP: f32 = 16.0;

const TILE_MIN_SIZE: f32 = 138.0;

pub fn tile_height(size: f32) -> f32 {
    size + 10.0 + kit::line_height_for(13.5) + kit::line_height_for(12.0)
}

pub fn draw_tile(app: &mut App, ui: &Ui, position: Pos2, size: f32, game: &Game, salt: &str, selected: bool) -> Option<TileAction> {
    let rect = Rect::from_min_size(position, vec2(size, tile_height(size)));
    let id = Id::new(salt).with(game.universe);
    let response = kit::interact_rect(ui, id, rect);
    let hover = kit::hover_amount(ui, id, ui.rect_contains_pointer(rect));
    let picture = Rect::from_min_size(pos2(position.x, position.y - 3.0 * hover), vec2(size, size));
    let painter = ui.painter().clone();

    draw_game_art(app, &painter, picture, kit::RADIUS, game, Art::Icon);
    let edge = match selected {
        true => Stroke::new(2.0, ACCENT),
        false => Stroke::new(1.0, kit::mix_colors(LINE, kit::accent_line(), hover)),
    };
    painter.rect_stroke(picture, kit::RADIUS, edge, StrokeKind::Inside);

    let name_top = position.y + size + 10.0;
    kit::draw_text_clipped(&painter, pos2(position.x, name_top), &game.name, &text_style(13.5, 600, TEXT), size);
    draw_player_count(&painter, pos2(position.x, name_top + kit::line_height_for(13.5)), game.players, &text_style(12.0, 400, DIM), size);

    let play = Rect::from_center_size(picture.right_bottom() - vec2(26.0, 26.0), vec2(36.0, 36.0));
    if hover > 0.01 && draw_play_dot(ui, id.with("play"), play, hover) {
        return Some(TileAction::Play);
    }

    response.clicked().then_some(TileAction::Open)
}

pub fn draw_play_dot(ui: &Ui, id: Id, rect: Rect, hover: f32) -> bool {
    let response = kit::interact_rect(ui, id, rect);
    let painter = ui.painter();
    let fill = match response.hovered() {
        true => kit::ACCENT_HOVER,
        false => ACCENT,
    };
    painter.circle_filled(rect.center(), rect.width() / 2.0, kit::with_alpha(fill, hover));
    kit::draw_icon(painter, "play", rect.center() + vec2(1.0, 0.0), 14.0, kit::with_alpha(kit::ON_ACCENT, hover));

    response.clicked()
}

pub fn tile_columns(width: f32) -> (usize, f32) {
    let columns = ((width + TILE_GAP) / (TILE_MIN_SIZE + TILE_GAP)).floor().max(1.0) as usize;
    let size = (width - TILE_GAP * (columns as f32 - 1.0)) / columns as f32;

    (columns, size)
}

pub fn draw_tiles(app: &mut App, ui: &Ui, position: Pos2, width: f32, games: &[Game], salt: &str) -> f32 {
    let (columns, size) = tile_columns(width);
    let full_tile_height = tile_height(size);
    let clip = ui.clip_rect();
    let featured = app.featured_game().map(|featured_game| featured_game.universe);
    let mut hit = None;

    for (index, game) in games.iter().enumerate() {
        let at = pos2(position.x + (index % columns) as f32 * (size + TILE_GAP), position.y + (index / columns) as f32 * (full_tile_height + 22.0));
        if !Rect::from_min_size(at, vec2(size, full_tile_height)).intersects(clip) {
            continue;
        }

        if let Some(action) = draw_tile(app, ui, at, size, game, salt, featured == Some(game.universe)) {
            hit = Some((action, game.clone()));
        }
    }

    handle_tile_action(app, hit);
    let rows = games.len().div_ceil(columns) as f32;

    rows * full_tile_height + (rows - 1.0).max(0.0) * 22.0
}

pub fn handle_tile_action(app: &mut App, hit: Option<(TileAction, Game)>) {
    match hit {
        Some((TileAction::Play, game)) => app.play(Some(game)),
        Some((TileAction::Open, game)) => app.open_game(game),
        None => {}
    }
}
