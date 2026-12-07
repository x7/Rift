use egui::{Id, Pos2, Rect, Sense, Ui, pos2, vec2};

use crate::App;
use crate::overlays::draw_modal_card;
use crate::ui::format;
use crate::ui::kit::{self, DIM, LINE, LINE_2, SURFACE_2, SURFACE_3, TEXT, text_style};
use crate::views::parts;

const MENU_WIDTH: f32 = 300.0;

pub(super) fn draw_account_menu(app: &mut App, ui: &mut Ui) {
    let account = match app.accounts.active().cloned() {
        Some(account) => account,
        None => {
            app.menu_open = false;
            return;
        }
    };

    let anchor = app.menu_anchor;
    let rect = Rect::from_min_size(pos2(anchor.right() - MENU_WIDTH, anchor.bottom() + 8.0), vec2(MENU_WIDTH, menu_height(app)));
    let clicked = ui.input(|input| input.pointer.any_click());
    let at = ui.input(|input| input.pointer.interact_pos());
    ui.allocate_rect(rect, Sense::hover());
    draw_modal_card(ui, rect);

    let left = rect.left() + 8.0;
    let width = rect.width() - 16.0;
    let painter = ui.painter().clone();
    let mut y = rect.top() + 16.0;

    parts::draw_avatar(app, &painter, pos2(rect.left() + 16.0 + 22.0, y + 22.0), 22.0, account.id, &account.display_name);
    let text_x = rect.left() + 16.0 + 44.0 + 12.0;
    kit::draw_text_clipped(&painter, pos2(text_x, y + 3.0), &account.display_name, &text_style(15.0, 700, TEXT), rect.right() - 16.0 - text_x);
    kit::draw_text_clipped(&painter, pos2(text_x, y + 3.0 + kit::line_height_for(15.0)), &format!("@{}", account.name), &text_style(12.5, 400, DIM), 130.0);
    if let Some(robux) = account.robux {
        draw_robux_pill(&painter, pos2(rect.right() - 16.0, y + 3.0 + kit::line_height_for(15.0)), robux);
    }

    y += 64.0;
    if draw_menu_row(ui, Rect::from_min_size(pos2(left, y), vec2(width, 38.0)), Id::new("mProfile"), "user", "View profile", TEXT) {
        let _ = open::that_detached(format!("https://www.roblox.com/users/{}/profile", account.id));
    }

    y += 38.0 + 8.0;
    kit::draw_divider(&painter, y, rect.left(), rect.right(), LINE);
    y += 9.0;
    y = draw_account_switcher(app, ui, left, y, width, account.id);

    if draw_menu_row(ui, Rect::from_min_size(pos2(left, y), vec2(width, 38.0)), Id::new("mAdd"), "plus", "Add another account", TEXT) {
        return app.start_login();
    }

    y += 38.0 + 8.0;
    kit::draw_divider(&painter, y, rect.left(), rect.right(), LINE);
    y += 9.0;
    if draw_menu_row(ui, Rect::from_min_size(pos2(left, y), vec2(width, 38.0)), Id::new("mOut"), "log-out", "Sign out", kit::ERROR) {
        return app.sign_out(account.id);
    }

    let outside = at.is_some_and(|position| !rect.contains(position) && !anchor.contains(position));
    if (clicked && outside) || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        app.menu_open = false;
    }
}

fn draw_menu_row(ui: &Ui, rect: Rect, id: Id, icon: &'static str, label: &str, color: egui::Color32) -> bool {
    let response = kit::interact_rect(ui, id, rect);
    let painter = ui.painter();
    if response.hovered() {
        kit::round_rect(painter, rect, kit::RADIUS, SURFACE_3, None);
    }

    kit::draw_icon(painter, icon, pos2(rect.left() + 20.0, rect.center().y), 15.0, color);
    kit::draw_text_centered_vertically(painter, rect.left() + 40.0, rect.center().y, label, &text_style(13.0, 600, color));

    response.clicked()
}

fn menu_height(app: &App) -> f32 {
    let others = app.accounts.list.len().saturating_sub(1) as f32;
    let switch = match others > 0.0 {
        true => 30.0 + others * 48.0,
        false => 0.0,
    };

    16.0 + 64.0 + 10.0 + 38.0 + 17.0 + switch + 38.0 + 17.0 + 38.0 + 8.0
}

fn draw_account_switcher(app: &mut App, ui: &Ui, left: f32, top: f32, width: f32, active: u64) -> f32 {
    let others: Vec<_> = app.accounts.list.iter().filter(|account| account.id != active).cloned().collect();
    if others.is_empty() {
        return top;
    }

    let painter = ui.painter().clone();
    kit::draw_text(&painter, pos2(left + 12.0, top + 6.0), "SWITCH ACCOUNT", &text_style(11.0, 700, DIM).with_letter_spacing(0.08));
    let mut y = top + 30.0;

    for account in others {
        let rect = Rect::from_min_size(pos2(left, y), vec2(width, 46.0));
        let response = kit::interact_rect(ui, Id::new("mSwitch").with(account.id), rect);
        if response.hovered() {
            kit::round_rect(&painter, rect, kit::RADIUS, SURFACE_3, None);
        }

        parts::draw_avatar(app, &painter, pos2(rect.left() + 12.0 + 15.0, rect.center().y), 15.0, account.id, &account.display_name);
        let text_x = rect.left() + 12.0 + 30.0 + 10.0;
        let top = rect.center().y - (kit::line_height_for(13.0) + kit::line_height_for(11.5)) / 2.0;
        kit::draw_text_clipped(&painter, pos2(text_x, top), &account.display_name, &text_style(13.0, 600, TEXT), rect.right() - 10.0 - text_x);
        kit::draw_text_clipped(&painter, pos2(text_x, top + kit::line_height_for(13.0)), &format!("@{}", account.name), &text_style(11.5, 400, DIM), rect.right() - 10.0 - text_x);
        if response.clicked() {
            app.switch_account(account.id);
        }

        y += 48.0;
    }

    y
}

fn draw_robux_pill(painter: &egui::Painter, right_middle: Pos2, robux: u64) {
    let label = format!("R$ {}", format::group_thousands(robux));
    let style = text_style(12.0, 700, TEXT);
    let width = kit::text_width(painter.ctx(), &label, &style) + 18.0;
    let rect = Rect::from_min_size(pos2(right_middle.x - width, right_middle.y - 2.0), vec2(width, 22.0));
    kit::round_rect(painter, rect, 11, SURFACE_2, Some(LINE_2));
    kit::draw_text_centered(painter, rect.center(), &label, &style);
}
