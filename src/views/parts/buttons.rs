use egui::{Id, Pos2, Rect, Stroke, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::Game;
use crate::ui::kit::{self, ACCENT, LINE, MUTED, SURFACE_2, SURFACE_3, TEXT, text_style};

pub fn draw_play_button(app: &mut App, ui: &Ui, position: Pos2, game: &Game, min_width: f32) -> f32 {
    let busy = app.is_busy();
    let label = match busy {
        true => "Installing",
        false => "Play",
    };
    let style = text_style(15.0, 700, kit::ON_ACCENT);
    let width = (28.0 + 14.0 + 9.0 + kit::text_width(ui.ctx(), label, &style) + 32.0).max(min_width);
    let rect = Rect::from_min_size(position, vec2(width, 44.0));
    let id = Id::new("playBtn");
    let response = kit::interact_rect(ui, id, rect);
    let hover = kit::hover_amount(ui, id, response.hovered() && !busy);
    let painter = ui.painter();
    let fill = match busy {
        true => kit::with_alpha(ACCENT, 0.75),
        false => kit::mix_colors(ACCENT, kit::ACCENT_HOVER, hover),
    };
    kit::round_rect(painter, rect, 22, fill, None);

    let inner = 14.0 + 9.0 + kit::text_width(ui.ctx(), label, &style);
    let x = rect.center().x - inner / 2.0;
    match busy {
        true => kit::draw_spinner(painter, pos2(x + 7.0, rect.center().y), 14.0, kit::ON_ACCENT),
        false => kit::draw_icon(painter, "play", pos2(x + 7.0, rect.center().y), 14.0, kit::ON_ACCENT),
    }

    kit::draw_text_centered_vertically(painter, x + 23.0, rect.center().y, label, &style);
    if response.clicked() && !busy {
        app.play(Some(game.clone()));
    }

    width
}

pub fn draw_round_icon_button(ui: &Ui, id: Id, rect: Rect, name: &'static str, active: bool) -> bool {
    let response = kit::interact_rect(ui, id, rect);
    let painter = ui.painter();
    let fill = match response.hovered() {
        true => kit::rgba(35, 41, 43, 0.95),
        false => kit::rgba(14, 17, 18, 0.65),
    };
    painter.circle_filled(rect.center(), rect.width() / 2.0, fill);
    painter.circle_stroke(rect.center(), rect.width() / 2.0 - 0.5, Stroke::new(1.0, kit::LINE_2));
    let color = match (active, response.hovered()) {
        (true, _) => ACCENT,
        (false, true) => TEXT,
        _ => kit::rgba(200, 208, 205, 1.0),
    };
    kit::draw_icon(painter, name, rect.center(), 16.0, color);

    response.clicked()
}

pub fn draw_game_buttons(app: &mut App, ui: &Ui, position: Pos2, game: &Game) -> f32 {
    let favorite = app.store.is_favorite(game.universe);
    let icon = match favorite {
        true => "star-fill",
        false => "star",
    };
    let star = Rect::from_min_size(position, vec2(44.0, 44.0));
    if draw_round_icon_button(ui, Id::new("gameFav"), star, icon, favorite) {
        app.store.edit(|store| store.set_favorite(game, !favorite));
    }

    let web = star.translate(vec2(54.0, 0.0));
    if draw_round_icon_button(ui, Id::new("gameWeb"), web, "external", false) {
        let _ = open::that_detached(format!("https://www.roblox.com/games/{}", game.place));
    }

    web.right() + 10.0
}

pub fn draw_pill_tabs(ui: &Ui, id: Id, position: Pos2, items: &[(&str, &str)], selected: &str) -> Option<String> {
    let style = text_style(12.5, 600, MUTED);
    let mut x = position.x;
    let mut picked = None;

    for (key, label) in items {
        let width = kit::text_width(ui.ctx(), label, &style) + 28.0;
        let rect = Rect::from_min_size(pos2(x, position.y), vec2(width, 30.0));
        let response = kit::interact_rect(ui, id.with(key), rect);
        let active = *key == selected;
        let (fill, border, color) = match (active, response.hovered()) {
            (true, _) => (ACCENT, None, kit::ON_ACCENT),
            (false, true) => (SURFACE_3, Some(kit::LINE_2), TEXT),
            _ => (SURFACE_2, Some(LINE), MUTED),
        };
        kit::round_rect(ui.painter(), rect, 15, fill, border);
        kit::draw_text_centered_vertically(ui.painter(), rect.left() + 14.0, rect.center().y, label, &style.with_color(color));

        if response.clicked() {
            picked = Some(key.to_string());
        }

        x += width + 8.0;
    }

    picked
}

pub fn enter_pressed(response: &egui::Response) -> bool {
    response.lost_focus() && response.ctx.input(|input| input.key_pressed(egui::Key::Enter))
}
