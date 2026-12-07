use egui::{CursorIcon, Pos2, Rect, ResizeDirection, ViewportCommand};

const RESIZE_EDGE: f32 = 5.0;

pub fn handle_resize_edges(context: &egui::Context) {
    let is_maximized = context.input(|input| input.viewport().maximized.unwrap_or(false));
    let screen = context.screen_rect();
    let position = match context.pointer_hover_pos() {
        Some(pointer) if !is_maximized => pointer,
        _ => return,
    };

    let directory = match resize_direction_at(screen, position) {
        Some(direction) => direction,
        None => return,
    };

    context.set_cursor_icon(resize_cursor(directory));
    if context.input(|input| input.pointer.primary_pressed()) {
        context.send_viewport_cmd(ViewportCommand::BeginResize(directory));
    }
}

fn resize_direction_at(screen: Rect, position: Pos2) -> Option<ResizeDirection> {
    let left = position.x - screen.left() < RESIZE_EDGE;
    let right = screen.right() - position.x < RESIZE_EDGE;
    let top = position.y - screen.top() < RESIZE_EDGE;
    let bottom = screen.bottom() - position.y < RESIZE_EDGE;

    match (left, right, top, bottom) {
        (true, _, true, _) => Some(ResizeDirection::NorthWest),
        (_, true, true, _) => Some(ResizeDirection::NorthEast),
        (true, _, _, true) => Some(ResizeDirection::SouthWest),
        (_, true, _, true) => Some(ResizeDirection::SouthEast),
        (true, _, _, _) => Some(ResizeDirection::West),
        (_, true, _, _) => Some(ResizeDirection::East),
        (_, _, true, _) => Some(ResizeDirection::North),
        (_, _, _, true) => Some(ResizeDirection::South),
        _ => None,
    }
}

fn resize_cursor(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
    }
}
