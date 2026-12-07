pub mod discover;
pub mod game;
pub mod parts;
pub mod home;
pub mod settings;
pub mod studio;

use egui::{Id, Rect, Ui};

use crate::App;
use crate::ui::{kit, scroll};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum View {
    Home,
    Discover,
    Studio,
    Settings,
    Game,
}

pub const PAGE_MAX_WIDTH: f32 = 1320.0;

impl App {
    pub fn navigate_to(&mut self, view: View) {
        self.menu_open = false;
        if self.view != view {
            self.view_changed_at = self.context.input(|input| input.time);
        }

        self.view = view;
    }
}

pub fn is_narrow(context: &egui::Context) -> bool {
    context.screen_rect().width() <= 1100.0
}

pub struct PageBounds {
    pub left: f32,
    pub right: f32,
}

pub fn page_bounds(rect: Rect, width: f32) -> PageBounds {
    let content_width = width.min(PAGE_MAX_WIDTH);
    let left = rect.left() + (width - content_width) / 2.0 + 36.0;

    PageBounds { left, right: left + content_width - 72.0 }
}

pub fn draw_page_header(ui: &Ui, bounds: &PageBounds, top: f32, title: &str, subtitle: &str) -> f32 {
    let painter = ui.painter();
    let title_style = kit::text_style(28.0, 800, kit::TEXT).with_letter_spacing(-0.03);
    kit::draw_text(painter, egui::pos2(bounds.left, top), title, &title_style);
    let style = kit::text_style(kit::BASE_FONT_SIZE, 400, kit::MUTED);
    let galley = kit::galley_wrap(ui.ctx(), subtitle, &style, bounds.right - bounds.left);
    let height = galley.rows.len() as f32 * style.line_height();
    kit::draw_galley(painter, egui::pos2(bounds.left, top + title_style.line_height() + 2.0), galley, &style);

    title_style.line_height() + 2.0 + height
}

pub fn draw(app: &mut App, ui: &mut Ui, main: Rect) {
    let since = (ui.input(|input| input.time) - app.view_changed_at) as f32;
    let alpha = (since / 0.15).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - alpha).powi(2);
    if alpha < 1.0 {
        ui.ctx().request_repaint();
    }

    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(main));
    child.set_clip_rect(main);
    child.multiply_opacity(eased);
    let id = Id::new("view").with(app.view);
    scroll::scroll_area(&mut child, id, main, |ui, area| match app.view {
        View::Home => home::draw(app, ui, main, area),
        View::Discover => discover::draw(app, ui, main, area),
        View::Studio => studio::draw(app, ui, main, area),
        View::Settings => settings::draw(app, ui, main, area),
        View::Game => game::draw(app, ui, main, area),
    });
}
