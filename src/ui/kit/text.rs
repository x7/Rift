use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, FontFamily, FontId, Galley, Painter, Pos2, pos2};

use super::*;

#[derive(Clone, Copy)]
pub struct Style {
    pub size: f32,
    pub weight: u16,
    pub color: Color32,
    pub letter_spacing: f32,
    pub monospace: bool,
    pub line_height_factor: f32,
}

pub const fn text_style(size: f32, weight: u16, color: Color32) -> Style {
    Style { size, weight, color, letter_spacing: 0.0, monospace: false, line_height_factor: LINE_HEIGHT }
}

impl Style {
    pub const fn with_letter_spacing(self, spacing: f32) -> Style {
        Style { letter_spacing: spacing, ..self }
    }

    pub const fn as_monospace(self) -> Style {
        Style { monospace: true, ..self }
    }

    pub const fn with_line_height(self, line_height: f32) -> Style {
        Style { line_height_factor: line_height, ..self }
    }

    pub const fn with_color(self, color: Color32) -> Style {
        Style { color, ..self }
    }

    pub fn line_height(&self) -> f32 {
        floor_to_layout_unit(self.size * self.line_height_factor)
    }

    pub fn font(&self) -> FontId {
        FontId::new(self.size, FontFamily::Name(font_family(self).into()))
    }
}

fn layout_job(text: &str, style: &Style, wrap_width: f32, max_rows: usize) -> LayoutJob {
    let mut job = LayoutJob::default();
    let format = TextFormat {
        font_id: style.font(),
        color: style.color,
        extra_letter_spacing: style.letter_spacing * style.size,
        line_height: Some(style.line_height()),
        ..Default::default()
    };
    job.append(text, 0.0, format);
    job.wrap = TextWrapping { max_width: wrap_width, max_rows, break_anywhere: max_rows == 1, overflow_character: Some('…') };

    job
}

pub fn galley(context: &egui::Context, text: &str, style: &Style) -> Arc<Galley> {
    context.fonts(|fonts| fonts.layout_job(layout_job(text, style, f32::INFINITY, usize::MAX)))
}

pub fn galley_clip(context: &egui::Context, text: &str, style: &Style, width: f32) -> Arc<Galley> {
    context.fonts(|fonts| fonts.layout_job(layout_job(text, style, width.max(1.0), 1)))
}

pub fn galley_wrap(context: &egui::Context, text: &str, style: &Style, width: f32) -> Arc<Galley> {
    context.fonts(|fonts| fonts.layout_job(layout_job(text, style, width.max(1.0), usize::MAX)))
}

pub fn galley_rows(context: &egui::Context, text: &str, style: &Style, width: f32, rows: usize) -> Arc<Galley> {
    context.fonts(|fonts| fonts.layout_job(layout_job(text, style, width.max(1.0), rows)))
}

pub fn text_width(context: &egui::Context, text: &str, style: &Style) -> f32 {
    galley(context, text, style).size().x
}

fn font_metrics(style: &Style) -> (f32, f32) {
    match style.monospace {
        true => (1.02, 0.3),
        false => (0.95, 0.25),
    }
}

pub fn floor_to_layout_unit(value: f32) -> f32 {
    (value * 64.0).floor() / 64.0
}

pub fn line_height_for(size: f32) -> f32 {
    floor_to_layout_unit(size * LINE_HEIGHT)
}

pub fn baseline(style: &Style) -> f32 {
    let (ascent, descent) = font_metrics(style);
    let (rounded_ascent, rounded_descent) = ((ascent * style.size).round(), (descent * style.size).round());

    ((style.line_height() - rounded_ascent - rounded_descent) / 2.0).floor() + rounded_ascent
}

fn galley_baseline(style: &Style) -> f32 {
    let (ascent, descent) = font_metrics(style);

    (style.size * (LINE_HEIGHT + ascent - descent) / 2.0 * 32.0).round() / 32.0
}

pub(super) fn snapped_text_top(painter: &Painter, top: f32, layout: &Style, base: f32) -> f32 {
    let pixels_per_point = painter.ctx().pixels_per_point();
    let snap = |value: f32| (value * pixels_per_point).round() / pixels_per_point;
    let line = layout.line_height();

    snap(top + base) - snap(galley_baseline(layout) + snap(line) - line)
}

fn draw_rows(painter: &Painter, top_left: Pos2, text_galley: Arc<Galley>, style: &Style, base: f32) {
    for (index, row) in text_galley.rows.iter().enumerate() {
        let text: String = row.glyphs.iter().map(|glyph| glyph.chr).collect();
        let row_galley = galley(painter.ctx(), text.trim_end(), style);
        let y = snapped_text_top(painter, top_left.y + index as f32 * style.line_height(), style, base);
        painter.galley(pos2(top_left.x + row.pos.x, y), row_galley, style.color);
    }
}

pub fn draw_galley(painter: &Painter, top_left: Pos2, galley: Arc<Galley>, style: &Style) {
    let base = baseline(style);
    if galley.rows.len() > 1 && galley.job.sections.len() == 1 {
        return draw_rows(painter, top_left, galley, style, base);
    }

    painter.galley(pos2(top_left.x, snapped_text_top(painter, top_left.y, style, base)), galley, style.color);
}

pub fn draw_text(painter: &Painter, top_left: Pos2, text: &str, style: &Style) -> f32 {
    let text_galley = galley(painter.ctx(), text, style);
    let width = text_galley.size().x;
    draw_galley(painter, top_left, text_galley, style);

    width
}

pub fn draw_text_centered_vertically(painter: &Painter, left: f32, middle_y: f32, text: &str, style: &Style) -> f32 {
    draw_text(painter, pos2(left, middle_y - style.line_height() / 2.0), text, style)
}

pub fn draw_text_clipped(painter: &Painter, top_left: Pos2, text: &str, style: &Style, max_width: f32) -> f32 {
    let galley = galley_clip(painter.ctx(), text, style, max_width);
    let width = galley.size().x;
    draw_galley(painter, top_left, galley, style);

    width
}

pub fn draw_text_centered(painter: &Painter, center: Pos2, text: &str, style: &Style) {
    let text_galley = galley(painter.ctx(), text, style);
    let at = pos2(center.x - text_galley.size().x / 2.0, center.y - style.line_height() / 2.0);
    draw_galley(painter, at, text_galley, style);
}

pub fn draw_text_right_aligned(painter: &Painter, right: f32, top: f32, text: &str, style: &Style) -> f32 {
    let text_galley = galley(painter.ctx(), text, style);
    let width = text_galley.size().x;
    draw_galley(painter, pos2(right - width, top), text_galley, style);

    width
}
