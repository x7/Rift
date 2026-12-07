use egui::{Area, Id, Order, Rect, pos2, vec2};

use crate::App;
use crate::ui::kit::{self, LINE_2, SURFACE_2, TEXT, text_style};

const TOAST_WIDTH: f32 = 360.0;
const LIFETIME: f64 = 3.6;
const FADE_IN: f64 = 0.15;
const FADE_OUT: f64 = 0.2;

pub struct Toast {
    id: u64,
    message: String,
    ok: bool,
    created_at: f64,
}

impl App {
    pub fn show_toast(&mut self, message: impl Into<String>, ok: bool) {
        let born = self.context.input(|input| input.time);
        let id = self.toasts.last().map(|toast| toast.id + 1).unwrap_or(0);
        self.toasts.push(Toast { id, message: message.into(), ok, created_at: born });
    }
}

fn toast_opacity(toast: &Toast, now: f64) -> f32 {
    let age = now - toast.created_at;
    let fade_in = (age / FADE_IN).min(1.0);
    let fade_out = 1.0 - ((age - LIFETIME) / FADE_OUT).clamp(0.0, 1.0);

    fade_in.min(fade_out) as f32
}

pub fn draw(app: &mut App, context: &egui::Context) {
    let now = context.input(|input| input.time);
    app.toasts.retain(|toast| now - toast.created_at < LIFETIME + FADE_OUT);
    if app.toasts.is_empty() {
        return;
    }

    let screen = context.screen_rect();
    let style = text_style(13.0, 400, TEXT);
    let mut bottom = screen.bottom() - 16.0;

    for toast in app.toasts.iter().rev() {
        let galley = kit::galley_wrap(context, &toast.message, &style, TOAST_WIDTH - 24.0 - 26.0);
        let height = galley.rows.len() as f32 * style.line_height() + 22.0;
        let width = galley.size().x + 24.0 + 26.0 + 2.0;
        let rect = Rect::from_min_size(pos2(screen.right() - 16.0 - width, bottom - height), vec2(width, height));
        bottom -= height + 8.0;

        let alpha = toast_opacity(toast, now);
        let (name, color) = match toast.ok {
            true => ("check", kit::OK),
            false => ("alert", kit::ERROR),
        };
        Area::new(Id::new("toast").with(toast.id)).order(Order::Debug).fixed_pos(rect.min).interactable(false).show(context, |ui| {
            ui.set_opacity(alpha);
            let painter = ui.painter();
            kit::draw_shadow(painter, rect, kit::RADIUS_LARGE, 8, 24, 0.4);
            kit::round_rect(painter, rect, kit::RADIUS_LARGE, SURFACE_2, Some(LINE_2));
            kit::draw_icon(painter, name, pos2(rect.left() + 21.0, rect.top() + 20.0), 16.0, color);
            kit::draw_galley(painter, pos2(rect.left() + 39.0, rect.top() + 11.0), galley, &style);
        });
    }

    context.request_repaint();
}
