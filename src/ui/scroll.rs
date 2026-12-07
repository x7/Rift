use egui::{Color32, CursorIcon, Id, Pos2, Rect, Sense, Ui, UiBuilder, pos2, vec2};

const BAR_WIDTH: f32 = 10.0;
const MIN_THUMB_HEIGHT: f32 = 18.0;

#[derive(Clone, Copy, Default)]
struct ScrollState {
    offset: f32,
    content_height: f32,
    grab_offset: Option<f32>,
    last_active: f64,
}

const LINGER_SECONDS: f64 = 1.0;
const FADE_SECONDS: f64 = 0.3;

pub struct ScrollArea {
    pub offset: f32,
    pub width: f32,
}

#[derive(Clone, Copy)]
struct ScrollHit {
    id: Id,
    view: Rect,
    can_scroll_up: bool,
    can_scroll_down: bool,
}

#[derive(Clone, Default)]
struct ScrollHits {
    frame: u64,
    current: Vec<ScrollHit>,
    previous: Vec<ScrollHit>,
}

fn hits_id() -> Id {
    Id::new("scroll-hits")
}

fn record_hit(ui: &Ui, hit: ScrollHit) {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|data| {
        let hits = data.get_temp_mut_or_default::<ScrollHits>(hits_id());
        if hits.frame != pass {
            hits.previous = std::mem::take(&mut hits.current);
            hits.frame = pass;
        }

        hits.current.push(hit);
    });
}

fn inner_area_takes_scroll(ui: &Ui, id: Id, view: Rect, at: Pos2, delta: f32) -> bool {
    let hits = ui.ctx().data(|data| data.get_temp::<ScrollHits>(hits_id())).unwrap_or_default();
    let previous = match hits.frame == ui.ctx().cumulative_pass_nr() {
        true => hits.previous,
        false => hits.current,
    };
    let can_scroll = |hit: &ScrollHit| match delta > 0.0 {
        true => hit.can_scroll_up,
        false => hit.can_scroll_down,
    };

    previous.iter().any(|hit| hit.id != id && hit.view.contains(at) && hit.view.area() < view.area() && can_scroll(hit))
}

fn load_state(ui: &Ui, id: Id) -> ScrollState {
    ui.ctx().data(|data| data.get_temp::<ScrollState>(id)).unwrap_or_default()
}

fn store_state(ui: &Ui, id: Id, state: ScrollState) {
    ui.ctx().data_mut(|data| data.insert_temp(id, state));
}

pub fn reset_scroll(context: &egui::Context, id: Id) {
    context.data_mut(|data| data.remove_temp::<ScrollState>(id));
}

fn wheel_delta(ui: &Ui, id: Id, view: Rect) -> f32 {
    let at = match ui.ctx().pointer_hover_pos().filter(|pointer| view.contains(*pointer)) {
        Some(pointer) => pointer,
        None => return 0.0,
    };

    if ui.ctx().layer_id_at(at) != Some(ui.layer_id()) {
        return 0.0;
    }

    let delta = ui.ctx().input(|input| input.smooth_scroll_delta.y);
    if delta == 0.0 || inner_area_takes_scroll(ui, id, view, at, delta) {
        return 0.0;
    }

    delta
}

fn thumb_rect(view: Rect, state: &ScrollState) -> Rect {
    let length = (view.height() * view.height() / state.content_height).max(MIN_THUMB_HEIGHT);
    let travel = view.height() - length;
    let max_offset = (state.content_height - view.height()).max(1.0);
    let top = view.top() + travel * (state.offset / max_offset);

    Rect::from_min_size(pos2(view.right() - BAR_WIDTH + 3.0, top + 3.0), vec2(BAR_WIDTH - 6.0, length - 6.0))
}

fn visibility(ui: &Ui, view: Rect, state: &mut ScrollState) -> f32 {
    let now = ui.input(|input| input.time);
    let moved = ui.input(|input| input.pointer.delta() != egui::Vec2::ZERO) && ui.rect_contains_pointer(view);
    if moved || state.grab_offset.is_some() {
        state.last_active = now;
    }

    let idle = now - state.last_active - LINGER_SECONDS;
    if idle < FADE_SECONDS {
        ui.ctx().request_repaint();
    }

    (1.0 - idle / FADE_SECONDS).clamp(0.0, 1.0) as f32
}

fn draw_scrollbar(ui: &Ui, id: Id, view: Rect, state: &mut ScrollState) {
    let alpha = visibility(ui, view, state);
    if alpha <= 0.0 {
        return;
    }

    let track = Rect::from_min_max(pos2(view.right() - BAR_WIDTH, view.top()), view.max);
    let response = ui.interact(track, id.with("bar"), Sense::click_and_drag());
    let thumb = thumb_rect(view, state);
    let max_offset = (state.content_height - view.height()).max(0.0);
    let travel = view.height() - thumb.height() - 6.0;

    if response.drag_started() {
        let at = response.interact_pointer_pos().map(|pointer| pointer.y).unwrap_or(thumb.center().y);
        state.grab_offset = Some(match thumb.expand(3.0).y_range().contains(at) {
            true => at - thumb.top(),
            false => thumb.height() / 2.0,
        });
    }

    if let (Some(grab), Some(at)) = (state.grab_offset.filter(|_| response.dragged()), response.interact_pointer_pos()) {
        let fraction = ((at.y - grab - view.top() - 3.0) / travel.max(1.0)).clamp(0.0, 1.0);
        state.offset = fraction * max_offset;
    }

    if response.drag_stopped() {
        state.grab_offset = None;
    }

    let highlighted = response.hovered() && thumb.expand(3.0).contains(response.hover_pos().unwrap_or_default()) || state.grab_offset.is_some();
    let color = match highlighted {
        true => Color32::from_rgb(0x3a, 0x36, 0x33),
        false => Color32::from_rgb(0x2e, 0x2a, 0x28),
    };
    let thumb = thumb_rect(view, state);
    ui.painter().rect_filled(thumb, 2, color.gamma_multiply(alpha));
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Default);
    }
}

pub fn scroll_area(ui: &mut Ui, id: Id, view: Rect, body: impl FnOnce(&mut Ui, &ScrollArea) -> f32) {
    let mut state = load_state(ui, id);
    let max_offset = (state.content_height - view.height()).max(0.0);
    let delta = wheel_delta(ui, id, view);
    state.offset = (state.offset - delta).clamp(0.0, max_offset);
    if delta != 0.0 {
        state.last_active = ui.input(|input| input.time);
    }

    let width = view.width();
    let inner = view;
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(id));
    child.set_clip_rect(inner.intersect(ui.clip_rect()));
    let area = ScrollArea { offset: state.offset, width };
    let content = body(&mut child, &area);

    let first = state.content_height == 0.0;
    state.content_height = content;
    state.offset = state.offset.clamp(0.0, (content - view.height()).max(0.0));
    if content > view.height() + 0.5 {
        draw_scrollbar(ui, id, view, &mut state);
    }

    if first {
        ui.ctx().request_repaint();
    }

    let max_offset = (content - view.height()).max(0.0);
    record_hit(ui, ScrollHit { id, view: view.intersect(ui.clip_rect()), can_scroll_up: state.offset > 0.0, can_scroll_down: state.offset < max_offset - 0.5 });
    store_state(ui, id, state);
}
