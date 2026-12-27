mod friends;
mod side;
mod stage;

use egui::{Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::Game;
use crate::ui::scroll::ScrollArea;
use crate::views::parts;
use self::friends::draw_friends;
use self::side::draw_join_card;
use self::stage::draw_stage;
use super::{View, page_bounds};

const SIDE_WIDTH: f32 = 300.0;

const GAP: f32 = 16.0;

pub fn draw(app: &mut App, ui: &mut Ui, main: Rect, area: &ScrollArea) -> f32 {
    let bounds = page_bounds(main, area.width);
    let top = main.top() - area.offset + 28.0;
    let width = bounds.right - bounds.left;
    let stage_height = (ui.ctx().screen_rect().height() * 0.42).clamp(280.0, 380.0);

    let stage_rect = Rect::from_min_size(pos2(bounds.left, top), vec2(width - SIDE_WIDTH - GAP, stage_height));
    draw_stage(app, ui, stage_rect);

    let side = Rect::from_min_max(pos2(stage_rect.right() + GAP, top), pos2(bounds.right, top + stage_height));
    draw_join_card(app, ui, side);

    let mut y = stage_rect.bottom() + 36.0;
    if app.accounts.active.is_some() {
        y += draw_friends(app, ui, pos2(bounds.left, y), width) + 34.0;
    }

    let rows = shelves(app);
    for (title, games, link) in rows {
        let (height, open) = parts::draw_section_header(ui, pos2(bounds.left, y), width, title, link);
        if open {
            app.navigate_to(View::Discover);
        }

        y += height;
        y += parts::draw_tiles(app, ui, pos2(bounds.left, y), width, &games, title) + 34.0;
    }

    y - 34.0 + 36.0 - (main.top() - area.offset)
}

fn shelves(app: &App) -> Vec<(&'static str, Vec<Game>, Option<&'static str>)> {
    let ui_width = app.context.screen_rect().width() - 72.0;
    let (columns, _) = parts::tile_columns(ui_width);
    let take = |list: &[Game]| list.iter().take(columns).cloned().collect::<Vec<_>>();
    let mut out = Vec::new();

    if !app.store.recent.is_empty() {
        out.push(("Jump back in", take(&app.store.recent), None));
    }

    if !app.store.favorites.is_empty() {
        out.push(("Favorites", take(&app.store.favorites), None));
    }

    let trending = app.sorts.list.as_ref().and_then(|sorts| sorts.first()).map(|sort| take(&sort.games));
    if let Some(games) = trending {
        out.push(("Trending now", games, Some("See all")));
    }

    out
}
