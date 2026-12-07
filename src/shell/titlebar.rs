use egui::{Id, Rect, Sense, Ui, ViewportCommand, pos2, vec2};

use crate::App;
use crate::ui::format;
use crate::ui::kit::{self, BACKGROUND, DIM, LINE, LINE_2, MUTED, SURFACE_2, SURFACE_3, TEXT, text_style};
use crate::views::{View, parts};

const NAV_ITEMS: &[(View, &str, &str)] = &[
    (View::Home, "Home", "home"),
    (View::Discover, "Discover", "compass"),
    (View::Studio, "Studio", "cube"),
    (View::Settings, "Settings", "sliders"),
];

pub(super) fn draw_titlebar(app: &mut App, ui: &mut Ui, rect: Rect) {
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 0, BACKGROUND);
    kit::draw_divider(&painter, rect.bottom() - 1.0, rect.left(), rect.right(), LINE);

    let middle = rect.center().y;
    let controls = Rect::from_min_max(pos2(rect.right() - 120.0, rect.top()), pos2(rect.right(), rect.bottom() - 1.0));
    let drag = ui.interact(Rect::from_min_max(rect.min, pos2(controls.left(), rect.bottom())), Id::new("titlebar"), Sense::click_and_drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    if drag.double_clicked() {
        toggle_maximized(ui.ctx());
    }

    let logo = Rect::from_center_size(pos2(rect.left() + 30.0, middle), vec2(22.0, 22.0));
    painter.image(app.logo.id(), logo, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
    kit::draw_text_centered_vertically(&painter, logo.right() + 10.0, middle, "Rift", &text_style(15.0, 700, TEXT));

    draw_nav(app, ui, rect);
    let chip_left = draw_runtime_chip(app, ui, controls.left() - 12.0, middle);
    draw_account_chip(app, ui, chip_left - 8.0, middle);

    let buttons: [(&str, &'static str); 3] = [("minimize", "tb-min"), ("maximize", "tb-max"), ("close", "tb-close")];
    for (index, (action, name)) in buttons.iter().enumerate() {
        let button_rect = Rect::from_min_size(pos2(controls.left() + index as f32 * 40.0, controls.top()), vec2(40.0, controls.height()));
        draw_window_button(ui, &painter, button_rect, action, name);
    }
}

fn draw_nav(app: &mut App, ui: &Ui, bar: Rect) {
    let style = text_style(13.0, 600, TEXT);
    let widths: Vec<f32> = NAV_ITEMS.iter().map(|(_, label, _)| 16.0 + 15.0 + 7.0 + kit::text_width(ui.ctx(), label, &style) + 16.0).collect();
    let total = widths.iter().sum::<f32>() + 8.0;
    let outer = Rect::from_center_size(bar.center(), vec2(total, 36.0));
    kit::round_rect(ui.painter(), outer, kit::RADIUS + 2, SURFACE_2, Some(LINE));

    let mut x = outer.left() + 4.0;
    for ((view, label, icon), width) in NAV_ITEMS.iter().zip(widths) {
        let rect = Rect::from_min_size(pos2(x, outer.top() + 4.0), vec2(width, 28.0));
        draw_nav_item(app, ui, rect, *view, label, icon);
        x += width;
    }
}

fn draw_nav_item(app: &mut App, ui: &Ui, rect: Rect, view: View, label: &str, icon: &'static str) {
    let id = Id::new("nav").with(label);
    let response = kit::interact_rect(ui, id, rect);
    let active = app.view == view;
    let hover = kit::hover_amount(ui, id, response.hovered() || active);
    let painter = ui.painter();
    if active {
        kit::round_rect(painter, rect, kit::RADIUS, SURFACE_3, Some(LINE_2));
    }

    let color = kit::mix_colors(MUTED, TEXT, hover);
    let icon_color = match active {
        true => kit::ACCENT,
        false => color,
    };
    kit::draw_icon(painter, icon, pos2(rect.left() + 16.0 + 7.5, rect.center().y), 15.0, icon_color);
    kit::draw_text_centered_vertically(painter, rect.left() + 16.0 + 15.0 + 7.0, rect.center().y, label, &text_style(13.0, 600, color));

    if response.clicked() {
        app.navigate_to(view);
    }
}

fn draw_runtime_chip(app: &mut App, ui: &Ui, right: f32, middle: f32) -> f32 {
    let job = app.install_progress.as_ref().map(|shared_progress| shared_progress.lock().unwrap().clone());
    let (ready_label, ready) = app.status_line();
    let label = match &job {
        Some(progress) if progress.total > 0 => format!("Installing · {}%", format::percent(progress.completed, progress.total)),
        Some(_) => "Working".to_string(),
        None => ready_label,
    };

    let style = text_style(12.5, 500, MUTED);
    let width = 12.0 + 8.0 + 8.0 + kit::text_width(ui.ctx(), &label, &style) + 12.0;
    let rect = Rect::from_min_size(pos2(right - width, middle - 15.0), vec2(width, 30.0));
    let response = kit::interact_rect(ui, Id::new("runtimeChip"), rect);
    let painter = ui.painter();
    let fill = match response.hovered() {
        true => SURFACE_3,
        false => SURFACE_2,
    };
    kit::round_rect(painter, rect, 15, fill, Some(LINE));

    let dot = pos2(rect.left() + 16.0, middle);
    match (job.is_some(), ready) {
        (true, _) => kit::draw_spinner(painter, dot, 10.0, kit::ACCENT),
        (false, true) => {
            painter.circle_filled(dot, 3.5, kit::OK);
        }
        _ => {
            painter.circle_filled(dot, 3.5, kit::WARNING);
        }
    }

    kit::draw_text_centered_vertically(painter, rect.left() + 28.0, middle, &label, &style.with_color(kit::mix_colors(MUTED, TEXT, response.hovered() as u8 as f32)));
    if response.clicked() {
        app.navigate_to(View::Settings);
    }

    rect.left()
}

fn draw_account_chip(app: &mut App, ui: &Ui, right: f32, middle: f32) {
    let account = app.accounts.active().cloned();
    let label = account.as_ref().map_or("Sign in".to_string(), |account| account.display_name.clone());
    let style = text_style(13.0, 600, TEXT);
    let lead = match account.is_some() {
        true => 4.0 + 24.0 + 8.0,
        false => 12.0 + 15.0 + 7.0,
    };
    let tail = match account.is_some() {
        true => 6.0 + 12.0 + 10.0,
        false => 14.0,
    };
    let width = lead + kit::text_width(ui.ctx(), &label, &style).min(140.0) + tail;
    let rect = Rect::from_min_size(pos2(right - width, middle - 16.0), vec2(width, 32.0));
    let response = kit::interact_rect(ui, Id::new("accountChip"), rect);
    let painter = ui.painter().clone();
    let fill = match (response.hovered() || app.menu_open, account.is_some()) {
        (true, _) => SURFACE_3,
        (false, true) => SURFACE_2,
        _ => kit::with_alpha(kit::ACCENT, 0.1),
    };
    let border = match account.is_some() {
        true => LINE,
        false => kit::accent_line(),
    };
    kit::round_rect(&painter, rect, 16, fill, Some(border));

    match &account {
        Some(account) => {
            parts::draw_avatar(app, &painter, pos2(rect.left() + 4.0 + 12.0, middle), 12.0, account.id, &account.display_name);
            kit::draw_text_clipped(&painter, pos2(rect.left() + lead, middle - style.line_height() / 2.0), &label, &style, 140.0);
            kit::draw_icon(&painter, "chevron-down", pos2(rect.right() - 10.0 - 6.0, middle), 12.0, MUTED);
        }
        None => {
            kit::draw_icon(&painter, "user", pos2(rect.left() + 12.0 + 7.5, middle), 15.0, kit::ACCENT);
            kit::draw_text_centered_vertically(&painter, rect.left() + lead, middle, &label, &style);
        }
    }

    app.menu_anchor = rect;
    if !response.clicked() {
        return;
    }

    match account {
        Some(_) => app.menu_open = !app.menu_open,
        None => app.start_login(),
    }
}

fn draw_window_button(ui: &Ui, painter: &egui::Painter, button_rect: Rect, action: &str, name: &'static str) {
    let response = ui.interact(button_rect, Id::new("tb").with(action), Sense::click());
    let close = action == "close";
    let (background, foreground) = match (response.hovered(), close) {
        (true, true) => (egui::Color32::from_rgb(0xc4, 0x2b, 0x1c), kit::WHITE),
        (true, false) => (SURFACE_3, TEXT),
        _ => (egui::Color32::TRANSPARENT, DIM),
    };
    painter.rect_filled(button_rect, 0, background);
    kit::draw_icon(painter, name, button_rect.center(), 11.0, foreground);

    if response.clicked() {
        run_window_action(ui.ctx(), action);
    }
}

fn toggle_maximized(context: &egui::Context) {
    let is_maximized = context.input(|input| input.viewport().maximized.unwrap_or(false));
    context.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
}

fn run_window_action(context: &egui::Context, action: &str) {
    match action {
        "minimize" => context.send_viewport_cmd(ViewportCommand::Minimized(true)),
        "maximize" => toggle_maximized(context),
        _ => context.send_viewport_cmd(ViewportCommand::Close),
    }
}
