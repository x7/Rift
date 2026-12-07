use egui::{Id, Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::client::Os;
use crate::ui::format;
use crate::ui::kit::{self, BASE_FONT_SIZE, ButtonKind, DIM, LINE, TEXT, button, text_style};
use crate::views::parts::{self, draw_wrapped_text};
use crate::views::settings::draw_section_title;

pub(super) fn draw_accounts_panel(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let mut y = position.y + draw_section_title(ui, position, "Roblox accounts");
    let list = app.accounts.list.clone();

    if list.is_empty() {
        let message = "Sign in to see your friends and Robux, and to join friends or a specific server.";
        y += draw_wrapped_text(ui, pos2(position.x, y), width, message, &text_style(12.5, 400, DIM)) + 14.0;
        let (sign_in, button_rect) = kit::draw_button(ui, Id::new("accSignIn"), pos2(position.x, y), &button(ButtonKind::Accent, "Sign in with Quick Login").icon("user"));
        if sign_in.clicked() {
            app.start_login();
        }

        return button_rect.bottom() - position.y;
    }

    for account in &list {
        y = draw_account_row(app, ui, pos2(position.x, y), width, account);
    }

    y += 14.0;
    let (add, button_rect) = kit::draw_button(ui, Id::new("accAdd"), pos2(position.x, y), &button(ButtonKind::Ghost, "Add account").small().icon("plus"));
    if add.clicked() {
        app.start_login();
    }

    let note = match app.os {
        Os::Linux => "Sober keeps its own Roblox login, so games open on whichever account is signed in to Sober. Rift uses the account in use for friends, Robux and server joins.",
        _ => "Games launch as the account in use.",
    };
    y = button_rect.bottom() + 12.0;
    y += draw_wrapped_text(ui, pos2(position.x, y), width, note, &text_style(12.0, 400, DIM));

    y - position.y
}

fn draw_account_row(app: &mut App, ui: &Ui, position: Pos2, width: f32, account: &crate::accounts::Account) -> f32 {
    let painter = ui.painter().clone();
    let height = 56.0;
    let middle = position.y + height / 2.0;
    parts::draw_avatar(app, &painter, pos2(position.x + 18.0, middle), 18.0, account.id, &account.display_name);

    let left = position.x + 36.0 + 12.0;
    let top = middle - (kit::line_height_for(BASE_FONT_SIZE) + kit::line_height_for(12.0)) / 2.0;
    kit::draw_text_clipped(&painter, pos2(left, top), &account.display_name, &text_style(BASE_FONT_SIZE, 600, TEXT), width - 220.0);
    let robux = account.robux.map(|amount| format!("  ·  R$ {}", format::group_thousands(amount))).unwrap_or_default();
    kit::draw_text_clipped(&painter, pos2(left, top + kit::line_height_for(BASE_FONT_SIZE)), &format!("@{}{robux}", account.name), &text_style(12.0, 400, DIM), width - 220.0);

    let out = Rect::from_min_size(pos2(position.x + width - 30.0, middle - 15.0), vec2(30.0, 30.0));
    if kit::icon_button(ui, Id::new("accOut").with(account.id), out, "log-out", 15.0).clicked() {
        app.sign_out(account.id);
    }

    let active = app.accounts.active == Some(account.id);
    let switch_button = match active {
        true => button(ButtonKind::Ghost, "In use").small().icon("check").disabled(true),
        false => button(ButtonKind::Ghost, "Use").small(),
    };
    let button_width = switch_button.measured_width(ui.ctx());
    let button_rect = Rect::from_min_size(pos2(out.left() - 8.0 - button_width, middle - switch_button.resolved_height() / 2.0), vec2(button_width, switch_button.resolved_height()));
    if kit::draw_button_in(ui, Id::new("accUse").with(account.id), button_rect, &switch_button).clicked() && !active {
        app.switch_account(account.id);
    }

    kit::draw_divider(&painter, position.y + height, position.x, position.x + width, LINE);

    position.y + height + 1.0
}
