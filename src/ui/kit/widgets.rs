use egui::{Color32, CursorIcon, Id, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonKind {
    Accent,
    Ghost,
}

pub struct Button<'a> {
    pub kind: ButtonKind,
    pub label: &'a str,
    pub icon: Option<&'static str>,
    pub small: bool,
    pub height: Option<f32>,
    pub disabled: bool,
}

pub fn button(kind: ButtonKind, label: &str) -> Button<'_> {
    Button { kind, label, icon: None, small: false, height: None, disabled: false }
}

impl<'a> Button<'a> {
    pub fn icon(self, name: &'static str) -> Self {
        Button { icon: Some(name), ..self }
    }

    pub fn small(self) -> Self {
        Button { small: true, ..self }
    }

    pub fn disabled(self, is_disabled: bool) -> Self {
        Button { disabled: is_disabled, ..self }
    }

    fn style(&self) -> Style {
        let size = match self.small {
            true => 12.0,
            false => 13.0,
        };
        let color = match self.kind {
            ButtonKind::Ghost => TEXT,
            _ => ON_ACCENT,
        };

        text_style(size, 550, color)
    }

    fn padding(&self) -> f32 {
        match self.small {
            true => 10.0,
            false => 14.0,
        }
    }

    pub fn resolved_height(&self) -> f32 {
        match (self.height, self.small) {
            (Some(height), _) => height,
            (None, true) => 28.0,
            (None, false) => 34.0,
        }
    }

    pub fn measured_width(&self, context: &egui::Context) -> f32 {
        let icon = match self.icon {
            Some(_) => 15.0 + 7.0,
            None => 0.0,
        };
        let label = match self.label.is_empty() {
            true => 0.0,
            false => text_width(context, self.label, &self.style()),
        };

        let border = match self.kind {
            ButtonKind::Ghost => 2.0,
            _ => 0.0,
        };

        self.padding() * 2.0 + icon + label + border
    }
}

fn button_colors(kind: ButtonKind, hover: f32) -> (Color32, Option<Color32>) {
    match kind {
        ButtonKind::Accent => (mix_colors(ACCENT, ACCENT_HOVER, hover), None),
        ButtonKind::Ghost => (mix_colors(SURFACE_2, SURFACE_3, hover), Some(LINE_2)),
    }
}

pub fn draw_button_in(ui: &Ui, id: Id, rect: Rect, button: &Button) -> Response {
    let painter = ui.painter();
    let response = match button.disabled {
        true => ui.interact(rect, id, Sense::hover()),
        false => interact_rect(ui, id, rect),
    };
    let hover_progress = hover_amount(ui, id, response.hovered());
    let (fill, border) = button_colors(button.kind, hover_progress);
    let alpha = match button.disabled {
        true => 0.45,
        false => 1.0,
    };
    round_rect(painter, rect, RADIUS, with_alpha(fill, alpha), border.map(|border_color| with_alpha(border_color, alpha)));

    let style = button.style();
    let style = style.with_color(with_alpha(style.color, alpha));
    let content_width = button.measured_width(ui.ctx()) - button.padding() * 2.0;
    let mut x = rect.center().x - content_width / 2.0;
    if let Some(name) = button.icon {
        draw_icon(painter, name, pos2(x + 7.5, rect.center().y), 15.0, style.color);
        x += 22.0;
    }

    if !button.label.is_empty() {
        draw_text_centered_vertically(painter, x, rect.center().y, button.label, &style);
    }

    response
}

pub fn draw_button(ui: &Ui, id: Id, position: Pos2, button: &Button) -> (Response, Rect) {
    let rect = Rect::from_min_size(position, vec2(button.measured_width(ui.ctx()), button.resolved_height()));

    (draw_button_in(ui, id, rect, button), rect)
}

pub fn icon_button(ui: &Ui, id: Id, rect: Rect, name: &'static str, size: f32) -> Response {
    let response = interact_rect(ui, id, rect);
    let hover = hover_amount(ui, id, response.hovered());
    let painter = ui.painter();
    if hover > 0.0 {
        round_rect(painter, rect, RADIUS, with_alpha(SURFACE_3, hover), None);
    }

    draw_icon(painter, name, rect.center(), size, mix_colors(MUTED, TEXT, hover));

    response
}

pub fn draw_toggle(ui: &Ui, id: Id, position: Pos2, enabled: bool) -> Rect {
    let rect = Rect::from_min_size(position, vec2(34.0, 20.0));
    let on_amount = ui.ctx().animate_bool_with_time(id.with("toggle"), enabled, 0.15);
    let painter = ui.painter();
    let fill = mix_colors(SURFACE_3, ACCENT, on_amount);
    let border = mix_colors(LINE_2, ACCENT, on_amount);
    painter.rect(rect, 10, fill, Stroke::new(1.0, border), StrokeKind::Inside);
    let knob = mix_colors(MUTED, WHITE, on_amount);
    painter.circle_filled(pos2(rect.left() + 10.0 + 14.0 * on_amount, rect.center().y), 7.0, knob);

    rect
}

pub fn draw_panel_title(painter: &Painter, position: Pos2, label: &str) {
    draw_text(painter, position, label, &text_style(15.0, 700, TEXT).with_letter_spacing(-0.01));
}

pub fn draw_input_frame(painter: &Painter, rect: Rect, focused: bool, background: Color32) {
    let border = match focused {
        true => accent_line(),
        false => LINE_2,
    };
    round_rect(painter, rect, RADIUS, background, Some(border));
}

pub struct TextField<'a> {
    pub value: &'a mut String,
    pub hint: &'a str,
    pub monospace: bool,
    pub padding_left: f32,
    pub background: Color32,
    pub max_length: Option<usize>,
}

pub fn text_field<'a>(value: &'a mut String, hint: &'a str) -> TextField<'a> {
    TextField { value, hint, monospace: false, padding_left: 11.0, background: BACKGROUND, max_length: None }
}

pub fn text_input(ui: &mut Ui, id: Id, rect: Rect, field: TextField) -> Response {
    let style = match field.monospace {
        true => text_style(BASE_FONT_SIZE, 400, TEXT).as_monospace(),
        false => text_style(BASE_FONT_SIZE, 400, TEXT),
    };
    let focused = ui.memory(|memory| memory.has_focus(id));
    draw_input_frame(ui.painter(), rect, focused, field.background);

    let top = snapped_text_top(ui.painter(), rect.center().y - style.line_height() / 2.0, &style.with_line_height(LINE_HEIGHT), baseline(&style));
    let inner = Rect::from_min_max(pos2(rect.left() + field.padding_left, top), pos2(rect.right() - 11.0, top + style.line_height()));
    let hint = egui::RichText::new(field.hint).color(DIM).font(style.font());
    let mut edit = egui::TextEdit::singleline(field.value)
        .id(id)
        .font(style.font())
        .text_color(TEXT)
        .hint_text(hint)
        .frame(false)
        .margin(egui::Margin::ZERO)
        .desired_width(inner.width());
    if let Some(max_length) = field.max_length {
        edit = edit.char_limit(max_length);
    }

    let response = ui.put(inner, edit);
    if ui.rect_contains_pointer(rect) {
        ui.ctx().set_cursor_icon(CursorIcon::Text);
    }

    let pressed = ui.interact(rect, id.with("frame"), Sense::click());
    if pressed.clicked() && !response.has_focus() {
        response.request_focus();
    }

    response
}
