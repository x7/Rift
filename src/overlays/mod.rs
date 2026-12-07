mod account_menu;
mod login;

use egui::{Area, Context, Id, Order, Pos2, Rect, Sense, Ui};

use crate::App;
use crate::ui::kit::{self, LINE_2, SURFACE, rgba};
use self::account_menu::draw_account_menu;
use self::login::draw_login_dialog;

pub fn draw(app: &mut App, context: &Context) {
    if app.login.is_some() {
        Area::new(Id::new("loginModal")).order(Order::Foreground).fixed_pos(Pos2::ZERO).show(context, |ui| draw_login_dialog(app, ui));
        return;
    }

    if app.menu_open {
        Area::new(Id::new("accountMenu")).order(Order::Foreground).fixed_pos(Pos2::ZERO).show(context, |ui| draw_account_menu(app, ui));
    }
}

fn draw_backdrop(ui: &mut Ui, alpha: f32) -> egui::Response {
    let screen = ui.ctx().screen_rect();
    let response = ui.allocate_rect(screen, Sense::click());
    ui.painter().rect_filled(screen, 0, rgba(0, 0, 0, alpha));

    response
}

fn draw_modal_card(ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    kit::draw_shadow(painter, rect, kit::RADIUS_LARGE, 12, 40, 0.5);
    kit::round_rect(painter, rect, kit::RADIUS_LARGE, SURFACE, Some(LINE_2));
}
