pub mod resize;
mod titlebar;

use egui::{Rect, Ui, pos2, vec2};

use crate::{App, views};
use self::titlebar::draw_titlebar;

pub const TITLE_HEIGHT: f32 = 52.0;

pub fn draw(app: &mut App, ui: &mut Ui) {
    let full = ui.max_rect();
    let bar = Rect::from_min_size(full.min, vec2(full.width(), TITLE_HEIGHT));
    let main = Rect::from_min_max(pos2(full.left(), bar.bottom()), full.max);

    views::draw(app, ui, main);
    draw_titlebar(app, ui, bar);
}
