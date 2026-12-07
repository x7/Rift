use egui::epaint::Shadow;
use egui::{Color32, CursorIcon, Id, Mesh, Painter, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::*;

pub fn round_rect(painter: &Painter, rect: Rect, radius: u8, fill: Color32, border: Option<Color32>) {
    let stroke = match border {
        Some(border_color) => Stroke::new(1.0, border_color),
        None => Stroke::NONE,
    };
    painter.rect(rect, radius, fill, stroke, StrokeKind::Inside);
}

pub fn draw_shadow(painter: &Painter, rect: Rect, radius: u8, offset_y: i8, blur: u8, alpha: f32) {
    let shadow = Shadow { offset: [0, offset_y], blur, spread: 0, color: rgba(0, 0, 0, alpha) };
    painter.add(shadow.as_shape(rect, radius));
}

pub fn vertical_gradient(painter: &Painter, rect: Rect, stops: &[(f32, Color32)]) {
    let mut mesh = Mesh::default();
    for (index, (stop, color)) in stops.iter().enumerate() {
        let y = rect.top() + rect.height() * stop;
        mesh.colored_vertex(pos2(rect.left(), y), *color);
        mesh.colored_vertex(pos2(rect.right(), y), *color);
        if index > 0 {
            let vertex_index = (index * 2) as u32;
            mesh.add_triangle(vertex_index - 2, vertex_index - 1, vertex_index);
            mesh.add_triangle(vertex_index - 1, vertex_index, vertex_index + 1);
        }
    }

    painter.add(Shape::mesh(mesh));
}

pub fn horizontal_gradient(painter: &Painter, rect: Rect, stops: &[(f32, Color32)]) {
    let mut mesh = Mesh::default();
    for (index, (stop, color)) in stops.iter().enumerate() {
        let x = rect.left() + rect.width() * stop;
        mesh.colored_vertex(pos2(x, rect.top()), *color);
        mesh.colored_vertex(pos2(x, rect.bottom()), *color);
        if index > 0 {
            let vertex_index = (index * 2) as u32;
            mesh.add_triangle(vertex_index - 2, vertex_index - 1, vertex_index);
            mesh.add_triangle(vertex_index - 1, vertex_index, vertex_index + 1);
        }
    }

    painter.add(Shape::mesh(mesh));
}

pub fn cover_uv_rect(size: [u32; 2], target: Vec2) -> Rect {
    let (image_width, image_height) = (size[0] as f32, size[1] as f32);
    let scale = (target.x / image_width).max(target.y / image_height);
    let (visible_width, visible_height) = (target.x / scale / image_width, target.y / scale / image_height);

    Rect::from_min_max(pos2((1.0 - visible_width) / 2.0, (1.0 - visible_height) / 2.0), pos2((1.0 + visible_width) / 2.0, (1.0 + visible_height) / 2.0))
}

pub fn interact_rect(ui: &Ui, id: Id, rect: Rect) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    response
}

pub fn hover_amount(ui: &Ui, id: Id, hovered: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id.with("hover"), hovered, 0.12)
}

pub fn draw_progress_track(painter: &Painter, rect: Rect, percent: f32, color: Color32) {
    painter.rect_filled(rect, radius_for(rect), SURFACE_3);
    if percent <= 0.0 {
        return;
    }

    let fill = Rect::from_min_size(rect.min, vec2(rect.width() * percent.min(1.0), rect.height()));
    painter.with_clip_rect(rect).rect_filled(fill, radius_for(rect), color);
}

fn radius_for(rect: Rect) -> u8 {
    (rect.height() / 2.0).round() as u8
}

pub fn draw_divider(painter: &Painter, y: f32, left: f32, right: f32, color: Color32) {
    painter.rect_filled(Rect::from_min_max(pos2(left, y), pos2(right, y + 1.0)), 0, color);
}
