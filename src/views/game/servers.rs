use egui::{Id, Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::Server;
use crate::ui::kit::{self, ACCENT, ButtonKind, DIM, MUTED, TEXT, button, text_style};
use crate::views::parts;
use super::PageBounds;

pub(super) fn draw_servers(app: &mut App, ui: &Ui, bounds: &PageBounds, y: f32) -> f32 {
    let (servers, game) = match app.game_page.as_ref() {
        Some(page) => (page.servers.clone(), page.game.clone()),
        None => return 0.0,
    };

    let painter = ui.painter();
    kit::draw_panel_title(painter, pos2(bounds.left, y), "Public servers");
    let refresh = Rect::from_min_size(pos2(bounds.right - 30.0, y - 4.0), vec2(30.0, 30.0));
    if kit::icon_button(ui, Id::new("srvRefresh"), refresh, "refresh", 15.0).clicked() {
        app.load_servers(false);
    }

    let top = y + kit::line_height_for(15.0) + 14.0;
    let list = match servers.list {
        Some(loaded) => loaded,
        None if servers.failed => {
            kit::draw_text(painter, pos2(bounds.left, top), "Couldn't load this game's servers.", &text_style(13.0, 400, DIM));
            let retry_button = button(ButtonKind::Ghost, "Try again").small().icon("refresh");
            let (retry, retry_rect) = kit::draw_button(ui, Id::new("serversRetry"), pos2(bounds.left, top + kit::line_height_for(13.0) + 12.0), &retry_button);
            if retry.clicked() {
                app.load_servers(false);
            }

            return retry_rect.bottom() - y;
        }
        None => {
            kit::draw_spinner(painter, pos2(bounds.left + 10.0, top + 10.0), 18.0, ACCENT);
            return top + 24.0 - y;
        }
    };

    if list.is_empty() {
        kit::draw_text(painter, pos2(bounds.left, top), "No public servers are running right now.", &text_style(13.0, 400, DIM));
        return top + kit::line_height_for(13.0) - y;
    }

    let mut row_y = top;
    for (index, server) in list.iter().enumerate() {
        let rect = Rect::from_min_size(pos2(bounds.left, row_y), vec2(bounds.right - bounds.left, 58.0));
        if draw_server_row(ui, rect, index, server) {
            app.join_server(&game, &server.id);
        }

        row_y += 58.0 + 8.0;
    }

    if servers.cursor.is_none() {
        return row_y - y;
    }

    let more_button = button(ButtonKind::Ghost, "Load more servers").disabled(servers.loading);
    let (more, more_rect) = kit::draw_button(ui, Id::new("srvMore"), pos2(bounds.left, row_y + 4.0), &more_button);
    if more.clicked() && !servers.loading {
        app.load_servers(true);
    }

    more_rect.bottom() - y
}

fn draw_server_row(ui: &Ui, rect: Rect, index: usize, server: &Server) -> bool {
    parts::draw_card(ui, rect);
    let painter = ui.painter();
    let middle = rect.center().y;
    let full = server.max_players > 0 && server.playing >= server.max_players;

    kit::draw_text_centered_vertically(painter, rect.left() + 18.0, middle, &format!("#{}", index + 1), &text_style(13.0, 700, DIM));
    let count = format!("{} / {}", server.playing, server.max_players);
    let count_width = kit::draw_text_centered_vertically(painter, rect.left() + 64.0, middle - 8.0, &count, &text_style(14.0, 700, TEXT));
    kit::draw_text_centered_vertically(painter, rect.left() + 64.0 + count_width + 6.0, middle - 8.0, "players", &text_style(12.0, 400, DIM));

    let fraction = match server.max_players {
        0 => 0.0,
        max_players => server.playing as f32 / max_players as f32,
    };
    let tone = match full {
        true => kit::WARNING,
        false => ACCENT,
    };
    kit::draw_progress_track(painter, Rect::from_min_size(pos2(rect.left() + 64.0, middle + 8.0), vec2(180.0, 4.0)), fraction, tone);

    let small = text_style(12.5, 500, MUTED);
    let x = rect.left() + 290.0;
    let ping = server.ping.map_or("–".to_string(), |milliseconds| format!("{milliseconds} ms"));
    kit::draw_icon(painter, "wifi", pos2(x + 8.0, middle), 14.0, DIM);
    kit::draw_text_centered_vertically(painter, x + 22.0, middle, &ping, &small);
    let fps = server.fps.map_or("–".to_string(), |frames| format!("{} fps", frames.round()));
    kit::draw_icon(painter, "activity", pos2(x + 118.0, middle), 14.0, DIM);
    kit::draw_text_centered_vertically(painter, x + 132.0, middle, &fps, &small);

    let label = match full {
        true => "Full",
        false => "Join",
    };
    let join_button = button(ButtonKind::Accent, label).small().icon("play").disabled(full);
    let button_width = join_button.measured_width(ui.ctx());
    let button_rect = Rect::from_min_size(pos2(rect.right() - 14.0 - button_width, middle - join_button.resolved_height() / 2.0), vec2(button_width, join_button.resolved_height()));

    kit::draw_button_in(ui, Id::new("srvJoin").with(&server.id), button_rect, &join_button).clicked() && !full
}
