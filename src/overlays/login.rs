use egui::{Id, Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::overlays::{draw_backdrop, draw_modal_card};
use crate::ui::kit::{self, ACCENT, ButtonKind, DIM, LINE, LINE_2, MUTED, SURFACE_2, TEXT, button, rgba, text_style};
use crate::views::parts::draw_wrapped_text;

const MODAL_WIDTH: f32 = 540.0;

const QUICK_LOGIN_PAGE: &str = "https://www.roblox.com/crossdevicelogin/ConfirmCode";

pub(super) fn draw_login_dialog(app: &mut App, ui: &mut Ui) {
    draw_backdrop(ui, 0.62);
    if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        return app.cancel_login();
    }

    let subtitle = "Rift uses Roblox Quick Login. You approve it on a device you're already signed in on, so your password never touches Rift.";
    let subtitle_style = text_style(13.0, 400, MUTED);
    let width = MODAL_WIDTH - 60.0;
    let subtitle_height = kit::galley_wrap(ui.ctx(), subtitle, &subtitle_style, width).rows.len() as f32 * subtitle_style.line_height();
    let height = 28.0 + kit::line_height_for(21.0) + 4.0 + subtitle_height + 22.0 + 172.0 + 22.0 + 18.0 + 34.0 + 20.0;
    let screen = ui.ctx().screen_rect();
    let rect = Rect::from_center_size(screen.center(), vec2(MODAL_WIDTH, height));
    draw_modal_card(ui, rect);

    let left = rect.left() + 30.0;
    let mut y = rect.top() + 28.0;
    let painter = ui.painter().clone();
    kit::draw_text(&painter, pos2(left, y), "Sign in to Roblox", &text_style(21.0, 800, TEXT).with_letter_spacing(-0.02));
    let close = Rect::from_min_size(pos2(rect.right() - 16.0 - 30.0, rect.top() + 16.0), vec2(30.0, 30.0));
    if kit::icon_button(ui, Id::new("loginClose"), close, "x", 15.0).clicked() {
        return app.cancel_login();
    }

    y += kit::line_height_for(21.0) + 4.0;
    y += draw_wrapped_text(ui, pos2(left, y), width, subtitle, &subtitle_style) + 22.0;

    let qr_code = Rect::from_min_size(pos2(left, y), vec2(172.0, 172.0));
    draw_qr_code(app, ui, qr_code);
    draw_code_panel(app, ui, Rect::from_min_max(pos2(qr_code.right() + 26.0, y), pos2(left + width, qr_code.bottom())));

    y = qr_code.bottom() + 22.0;
    kit::draw_divider(&painter, y, rect.left(), rect.right(), LINE);
    draw_login_footer(app, ui, pos2(left, y + 18.0), width);
}

fn draw_qr_code(app: &mut App, ui: &Ui, rect: Rect) {
    let painter = ui.painter().clone();
    kit::round_rect(&painter, rect, kit::RADIUS, kit::WHITE, None);
    let code = app.login.as_ref().and_then(|login| login.code.clone());
    let texture_id = code.and_then(|login_code| app.images.texture_for_url(&crate::roblox::auth::quick_login_qr_url(&login_code)).map(|texture| texture.id()));
    let inner = rect.shrink(10.0);

    match texture_id {
        Some(id) => {
            painter.image(id, inner, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), kit::WHITE);
        }
        None => kit::draw_spinner(&painter, rect.center(), 22.0, rgba(14, 17, 18, 1.0)),
    }
}

fn draw_code_panel(app: &App, ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    let login = match app.login.as_ref() {
        Some(login) => login,
        None => return,
    };

    kit::draw_text(painter, rect.min, "YOUR CODE", &text_style(11.0, 700, DIM).with_letter_spacing(0.08));
    let code = login.code.as_ref().map(|quick_code| quick_code.code.clone()).unwrap_or_default();
    let tile_width = ((rect.width() - 5.0 * 6.0) / 6.0).min(42.0);
    let top = rect.top() + kit::line_height_for(11.0) + 8.0;
    for index in 0..6 {
        let tile = Rect::from_min_size(pos2(rect.left() + index as f32 * (tile_width + 6.0), top), vec2(tile_width, 52.0));
        kit::round_rect(painter, tile, kit::RADIUS, SURFACE_2, Some(LINE_2));
        let character = code.chars().nth(index).map(String::from).unwrap_or_default();
        kit::draw_text_centered(painter, tile.center(), &character, &text_style(24.0, 800, TEXT));
    }

    let steps = "On your phone open the Roblox app, go to Settings › Quick Log In and scan the QR, or type the code at roblox.com/crossdevicelogin.";
    let steps_y = top + 52.0 + 16.0;
    let steps_height = draw_wrapped_text(ui, pos2(rect.left(), steps_y), rect.width(), steps, &text_style(12.5, 400, MUTED));
    draw_login_status(ui, pos2(rect.left(), (steps_y + steps_height + 14.0).min(rect.bottom() - 20.0)), rect.width(), login);
}

fn draw_login_status(ui: &Ui, position: Pos2, width: f32, login: &crate::accounts::session::Login) {
    let painter = ui.painter();
    let middle = position.y + 10.0;
    if let Some(error) = &login.error {
        kit::draw_icon(painter, "alert", pos2(position.x + 8.0, middle), 15.0, kit::ERROR);
        kit::draw_text_clipped(painter, pos2(position.x + 24.0, position.y), error, &text_style(12.5, 500, kit::ERROR), width - 24.0);
        return;
    }

    let (text, done) = match (&login.linked_account, login.finishing) {
        (_, true) => ("Signing you in".to_string(), false),
        (Some(name), false) => (format!("Approve the sign in for @{name} on your device"), true),
        _ => ("Waiting for the code".to_string(), false),
    };

    match done {
        true => kit::draw_icon(painter, "smartphone", pos2(position.x + 8.0, middle), 15.0, ACCENT),
        false => kit::draw_spinner(painter, pos2(position.x + 8.0, middle), 14.0, ACCENT),
    }

    kit::draw_text_clipped(painter, pos2(position.x + 24.0, middle - kit::line_height_for(12.5) / 2.0), &text, &text_style(12.5, 600, TEXT), width - 24.0);
}

fn draw_login_footer(app: &mut App, ui: &Ui, position: Pos2, width: f32) {
    let web_button = button(ButtonKind::Ghost, "Open Quick Login page").icon("external");
    let (open, _) = kit::draw_button(ui, Id::new("loginWeb"), position, &web_button);
    if open.clicked() {
        let _ = open::that_detached(QUICK_LOGIN_PAGE);
    }

    let cancel = button(ButtonKind::Ghost, "Cancel");
    let cancel_width = cancel.measured_width(ui.ctx());
    if kit::draw_button(ui, Id::new("loginCancel"), pos2(position.x + width - cancel_width, position.y), &cancel).0.clicked() {
        app.cancel_login();
    }
}
