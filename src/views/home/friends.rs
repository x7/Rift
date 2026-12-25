use egui::{Color32, Id, Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::friends::{Friend, Presence};
use crate::ui::kit::{self, ACCENT, DIM, TEXT, rgba, text_style};
use crate::views::parts;

const FRIEND_WIDTH: f32 = 84.0;

pub(super) fn draw_friends(app: &mut App, ui: &Ui, position: Pos2, width: f32) -> f32 {
    let (list, failed) = (app.friends.list.clone(), app.friends.failed);
    let online = list.iter().flatten().filter(|friend| friend.presence != Presence::Offline).count();
    let title = match &list {
        Some(loaded) if !loaded.is_empty() => format!("Friends · {online} online"),
        _ => "Friends".to_string(),
    };
    let (height, refresh) = parts::draw_section_header(ui, position, width, &title, Some("Refresh"));
    if refresh {
        app.refresh_friends();
    }

    let top = position.y + height;
    let list = match list {
        Some(loaded) => loaded,
        None if failed => {
            kit::draw_text(ui.painter(), pos2(position.x, top), "Couldn't load your friends, press Refresh to try again.", &text_style(13.0, 400, DIM));
            return height + kit::line_height_for(13.0);
        }
        None => {
            kit::draw_spinner(ui.painter(), pos2(position.x + 10.0, top + 10.0), 18.0, ACCENT);
            return height + 24.0;
        }
    };

    if list.is_empty() {
        kit::draw_text(ui.painter(), pos2(position.x, top), "No friends to show yet.", &text_style(13.0, 400, DIM));
        return height + kit::line_height_for(13.0);
    }

    let fit = ((width + 12.0) / (FRIEND_WIDTH + 12.0)).floor() as usize;
    let mut hit = None;
    for (index, friend) in list.iter().take(fit).enumerate() {
        let rect = Rect::from_min_size(pos2(position.x + index as f32 * (FRIEND_WIDTH + 12.0), top), vec2(FRIEND_WIDTH, 64.0 + 10.0 + 36.0));
        if draw_friend(app, ui, rect, friend) {
            hit = Some(friend.clone());
        }
    }

    if let Some(friend) = hit {
        open_friend(app, &friend);
    }

    height + 64.0 + 10.0 + 36.0
}

fn presence_color(presence: &Presence) -> Option<Color32> {
    match presence {
        Presence::InGame => Some(ACCENT),
        Presence::Online => Some(Color32::from_rgb(0x5a, 0xa9, 0xe6)),
        Presence::Studio => Some(kit::WARNING),
        Presence::Offline => None,
    }
}

fn status_text(friend: &Friend) -> String {
    match (&friend.presence, friend.location.is_empty()) {
        (Presence::InGame, false) => friend.location.clone(),
        (Presence::InGame, true) => "In a game".into(),
        (Presence::Online, _) => "Online".into(),
        (Presence::Studio, _) => "In Studio".into(),
        (Presence::Offline, _) => "Offline".into(),
    }
}

fn open_friend(app: &mut App, friend: &Friend) {
    if friend.presence == Presence::InGame {
        return app.join_friend(friend);
    }

    let _ = open::that_detached(format!("https://www.roblox.com/users/{}/profile", friend.id));
}

fn draw_friend(app: &mut App, ui: &Ui, rect: Rect, friend: &Friend) -> bool {
    let id = Id::new("friend").with(friend.id);
    let response = kit::interact_rect(ui, id, rect);
    let hover = kit::hover_amount(ui, id, response.hovered());
    let painter = ui.painter().clone();
    let center = pos2(rect.center().x, rect.top() + 32.0 - 3.0 * hover);
    let ring = presence_color(&friend.presence);

    parts::draw_avatar(app, &painter, center, 30.0, friend.id, &friend.display_name);
    if let Some(ring_color) = ring {
        painter.circle_stroke(center, 31.5, egui::Stroke::new(2.0, ring_color));
        let dot = center + vec2(21.0, 21.0);
        painter.circle_filled(dot, 7.0, kit::BACKGROUND);
        painter.circle_filled(dot, 4.5, ring_color);
    }

    if ring.is_none() {
        painter.circle_filled(center, 30.0, rgba(14, 17, 18, 0.45));
    }

    let name = text_style(12.5, 600, TEXT);
    let galley = kit::galley_clip(ui.ctx(), &friend.display_name, &name, rect.width());
    let name_y = rect.top() + 64.0 + 10.0;
    kit::draw_galley(&painter, pos2(rect.center().x - galley.size().x / 2.0, name_y), galley, &name);
    let subtitle = text_style(11.5, 500, ring.unwrap_or(DIM));
    let status_galley = kit::galley_clip(ui.ctx(), &status_text(friend), &subtitle, rect.width());
    kit::draw_galley(&painter, pos2(rect.center().x - status_galley.size().x / 2.0, name_y + name.line_height()), status_galley, &subtitle);

    response.clicked()
}
