use egui::epaint::RectShape;
use egui::{Id, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::client::install::Progress;
use crate::ui::format::percent;
use crate::ui::kit::{self, ACCENT, BASE_FONT_SIZE, DIM, LINE, MUTED, SURFACE_3, TEXT, text_style};

pub fn draw_section_header(ui: &Ui, position: Pos2, width: f32, title: &str, link: Option<&str>) -> (f32, bool) {
    let style = text_style(17.0, 700, TEXT).with_letter_spacing(-0.01);
    kit::draw_text(ui.painter(), position, title, &style);
    let height = style.line_height() + 14.0;
    let label = match link {
        Some(link_label) => link_label,
        None => return (height, false),
    };

    let link_style = text_style(12.5, 600, MUTED);
    let link_width = kit::text_width(ui.ctx(), label, &link_style);
    let rect = Rect::from_min_size(pos2(position.x + width - link_width - 18.0, position.y), vec2(link_width + 18.0, style.line_height()));
    let response = kit::interact_rect(ui, Id::new("section").with(title), rect);
    let color = match response.hovered() {
        true => ACCENT,
        false => MUTED,
    };
    kit::draw_text_centered_vertically(ui.painter(), rect.left(), rect.center().y, label, &link_style.with_color(color));
    kit::draw_icon(ui.painter(), "chevron-right", pos2(rect.right() - 6.0, rect.center().y), 13.0, color);

    (height, response.clicked())
}

pub fn draw_card(ui: &Ui, rect: Rect) {
    kit::round_rect(ui.painter(), rect, kit::RADIUS_LARGE, kit::SURFACE, Some(LINE));
}

pub fn reserve_panel_slot(ui: &Ui) -> egui::layers::ShapeIdx {
    ui.painter().add(Shape::Noop)
}

pub fn fill_panel(ui: &Ui, slot: egui::layers::ShapeIdx, rect: Rect) {
    let shape = RectShape::new(rect, kit::RADIUS_LARGE, kit::SURFACE, Stroke::new(1.0, LINE), StrokeKind::Inside);
    ui.painter().set(slot, shape);
}

pub fn draw_wrapped_text(ui: &Ui, position: Pos2, width: f32, text: &str, style: &kit::Style) -> f32 {
    let galley = kit::galley_wrap(ui.ctx(), text, style, width);
    let height = galley.rows.len() as f32 * style.line_height();
    kit::draw_galley(ui.painter(), position, galley, style);

    height
}

pub fn draw_toggle_row(ui: &Ui, position: Pos2, width: f32, row: (&str, &str, &str, bool), y: &mut f32) -> bool {
    let (id, label, subtitle, enabled) = row;
    let title_style = text_style(BASE_FONT_SIZE, 550, TEXT);
    let small = text_style(12.5, 400, DIM);
    let painter = ui.painter();
    let top = position.y + 11.0;
    kit::draw_text(painter, pos2(position.x, top), label, &title_style);
    let subtitle_height = draw_wrapped_text(ui, pos2(position.x, top + title_style.line_height()), width - 34.0 - 16.0, subtitle, &small);
    let height = title_style.line_height() + subtitle_height;
    let toggle_id = Id::new(id);
    let toggle_rect = kit::draw_toggle(ui, toggle_id, pos2(position.x + width - 34.0, top + height / 2.0 - 10.0), enabled);
    let line_y = top + height + 11.0;
    kit::draw_divider(painter, line_y, position.x, position.x + width, LINE);
    *y = line_y + 1.0;

    kit::interact_rect(ui, toggle_id.with("hit"), toggle_rect).clicked()
}

pub fn draw_progress_block(painter: &Painter, position: Pos2, width: f32, progress: &Progress) {
    let style = text_style(12.0, 550, TEXT);
    let label = match progress.label.is_empty() {
        true => "Preparing",
        false => progress.label.as_str(),
    };
    kit::draw_text(painter, position, label, &style);

    let track = Rect::from_min_size(pos2(position.x, position.y + style.line_height() + 6.0), vec2(width, 4.0));
    if progress.total > 0 {
        let count = format!("{} / {} MB", progress.completed / 1_048_576, progress.total / 1_048_576);
        kit::draw_text_right_aligned(painter, position.x + width, position.y, &count, &text_style(12.0, 400, MUTED));
        kit::draw_progress_track(painter, track, percent(progress.completed, progress.total) as f32 / 100.0, ACCENT);
        return;
    }

    painter.rect_filled(track, 2, SURFACE_3);
    let time = painter.ctx().input(|input| input.time) as f32;
    let phase = (time / 1.1).fract();
    let eased = 0.5 - (phase * std::f32::consts::PI).cos() / 2.0;
    let bar_width = width * 0.3;
    let x = position.x - bar_width + eased * bar_width * 4.4;
    let bar = Rect::from_min_size(pos2(x, track.top()), vec2(bar_width, 4.0)).intersect(track);
    if bar.width() > 0.0 {
        painter.rect_filled(bar, 0, ACCENT);
    }

    painter.ctx().request_repaint();
}
