use egui::{Id, Pos2, Rect, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::{Game, Sort};
use crate::ui::images::Art;
use crate::ui::kit::{self, ACCENT, ButtonKind, DIM, LINE, TEXT, button, rgba, text_style};
use crate::ui::scroll::ScrollArea;
use crate::views::parts::{self, TileAction};
use super::{draw_page_header, page_bounds};

const PILL_SORT_COUNT: usize = 5;
const WIDE_CARD_MIN_WIDTH: f32 = 300.0;

pub fn draw(app: &mut App, ui: &mut Ui, main: Rect, area: &ScrollArea) -> f32 {
    let bounds = page_bounds(main, area.width);
    let top = main.top() - area.offset + 28.0;
    let header_height = draw_page_header(ui, &bounds, top, "Discover", "What people are playing on Roblox right now.");
    let width = bounds.right - bounds.left;

    let bar_top = top + header_height + 22.0;
    let sorts = app.sorts.list.clone().unwrap_or_default();
    draw_toolbar(app, ui, bounds.left, width, bar_top, &sorts);

    let body_top = bar_top + 30.0 + 52.0 + 30.0;
    let height = draw_discover_body(app, ui, bounds.left, body_top, width, &sorts);

    body_top + height + 36.0 - (main.top() - area.offset)
}

fn draw_toolbar(app: &mut App, ui: &mut Ui, left: f32, width: f32, top: f32, sorts: &[Sort]) {
    let search = Rect::from_min_size(pos2(left, top), vec2(width.min(520.0), 42.0));
    let field = kit::TextField { padding_left: 40.0, ..kit::text_field(&mut app.query, "Search every game on Roblox") };
    let response = kit::text_input(ui, Id::new("discSearch"), search, field);
    kit::draw_icon(ui.painter(), "search", pos2(search.left() + 20.0, search.center().y), 16.0, DIM);
    if parts::enter_pressed(&response) {
        app.run_search();
    }

    let keys: Vec<String> = (0..sorts.len().min(PILL_SORT_COUNT)).map(|index| index.to_string()).collect();
    let mut items = vec![("all", "Everything")];
    items.extend(keys.iter().zip(sorts).map(|(key, label)| (key.as_str(), label.title.as_str())));

    let selected_tab = match app.search.results.is_some() {
        true => "",
        false => app.discover_tab.as_str(),
    };
    let picked = parts::draw_pill_tabs(ui, Id::new("discTabs"), pos2(left, search.bottom() + 14.0), &items, selected_tab);
    if let Some(key) = picked {
        app.discover_tab = key;
        app.search.clear();
    }
}

fn draw_discover_body(app: &mut App, ui: &Ui, left: f32, top: f32, width: f32, sorts: &[Sort]) -> f32 {
    if app.search.searching() || app.sorts.list.is_none() {
        kit::draw_spinner(ui.painter(), pos2(left + 10.0, top + 10.0), 18.0, ACCENT);
        return 24.0;
    }

    if let Some((query, games)) = app.search.results.clone() {
        return draw_results(app, ui, left, top, width, &query, &games);
    }

    let picked = app.discover_tab.parse::<usize>().ok().and_then(|index| sorts.get(index));
    if let Some(sort) = picked {
        return parts::draw_tiles(app, ui, pos2(left, top), width, &sort.games, &sort.title);
    }

    draw_sections(app, ui, left, top, width, sorts)
}

fn draw_sections(app: &mut App, ui: &Ui, left: f32, top: f32, width: f32, sorts: &[Sort]) -> f32 {
    if sorts.is_empty() {
        kit::draw_text(ui.painter(), pos2(left, top), "Couldn't reach Roblox, will keep trying. Search still works.", &text_style(13.0, 400, DIM));
        return kit::line_height_for(13.0);
    }

    let (columns, _) = parts::tile_columns(width);
    let mut y = top;
    for (index, sort) in sorts.iter().enumerate() {
        let link = (index < PILL_SORT_COUNT).then_some("See all");
        let (height, open) = parts::draw_section_header(ui, pos2(left, y), width, &sort.title, link);
        if open {
            app.discover_tab = index.to_string();
        }

        y += height;
        y += match index {
            0 => draw_spotlight(app, ui, pos2(left, y), width, &sort.games),
            _ => {
                let shown: Vec<Game> = sort.games.iter().take(columns).cloned().collect();
                parts::draw_tiles(app, ui, pos2(left, y), width, &shown, &sort.title)
            }
        };
        y += 34.0;
    }

    y - 34.0 - top
}

fn draw_results(app: &mut App, ui: &Ui, left: f32, top: f32, width: f32, query: &str, games: &[Game]) -> f32 {
    let style = text_style(17.0, 700, TEXT).with_letter_spacing(-0.01);
    let label = format!("{} results for \u{201c}{query}\u{201d}", games.len());
    let label_width = kit::draw_text_centered_vertically(ui.painter(), left, top + 14.0, &label, &style);
    let clear_button = button(ButtonKind::Ghost, "Clear").small().icon("x");
    let (clear, _) = kit::draw_button(ui, Id::new("discClear"), pos2(left + label_width + 14.0, top + 1.0), &clear_button);
    if clear.clicked() {
        app.search.clear();
        app.query.clear();
    }

    let y = top + 28.0 + 18.0;
    if games.is_empty() {
        kit::draw_text(ui.painter(), pos2(left, y), "Nothing matched that.", &text_style(13.0, 400, DIM));
        return y - top + kit::line_height_for(13.0);
    }

    y - top + parts::draw_tiles(app, ui, pos2(left, y), width, games, "results")
}

fn draw_spotlight(app: &mut App, ui: &Ui, position: Pos2, width: f32, games: &[Game]) -> f32 {
    let columns = ((width + parts::TILE_GAP) / (WIDE_CARD_MIN_WIDTH + parts::TILE_GAP)).floor().max(1.0) as usize;
    let card_width = (width - parts::TILE_GAP * (columns as f32 - 1.0)) / columns as f32;
    let card_height = (card_width * 9.0 / 16.0).round();
    let mut hit = None;

    for (index, game) in games.iter().take(columns).enumerate() {
        let rect = Rect::from_min_size(pos2(position.x + index as f32 * (card_width + parts::TILE_GAP), position.y), vec2(card_width, card_height));
        if let Some(action) = draw_wide_card(app, ui, rect, game, index + 1) {
            hit = Some((action, game.clone()));
        }
    }

    parts::handle_tile_action(app, hit);

    card_height
}

fn draw_wide_card(app: &mut App, ui: &Ui, rect: Rect, game: &Game, rank: usize) -> Option<TileAction> {
    let id = Id::new("wide").with(game.universe);
    let response = kit::interact_rect(ui, id, rect);
    let hover = kit::hover_amount(ui, id, ui.rect_contains_pointer(rect));
    let painter = ui.painter().clone();

    parts::draw_game_art(app, &painter, rect, kit::RADIUS_LARGE, game, Art::Banner);
    let background = |alpha: f32| rgba(14, 17, 18, alpha);
    kit::vertical_gradient(&painter, rect.shrink(0.5), &[(0.0, background(0.0)), (0.35, background(0.05)), (0.7, background(0.6)), (1.0, background(0.94))]);
    let edge = kit::mix_colors(LINE, kit::accent_line(), hover);
    painter.rect_stroke(rect, kit::RADIUS_LARGE, Stroke::new(1.0, edge), StrokeKind::Inside);

    let number = format!("{rank:02}");
    let rank_style = text_style(12.0, 800, kit::ON_ACCENT);
    let rank_rect = Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(kit::text_width(ui.ctx(), &number, &rank_style) + 16.0, 24.0));
    kit::round_rect(&painter, rank_rect, 12, ACCENT, None);
    kit::draw_text_centered(&painter, rank_rect.center(), &number, &rank_style);

    let left = rect.left() + 18.0;
    let max_width = rect.width() - 36.0 - 48.0;
    let subtitle = text_style(12.5, 500, kit::rgba(200, 208, 205, 1.0));
    let subtitle_top = rect.bottom() - 16.0 - subtitle.line_height();
    let name = text_style(17.0, 700, TEXT).with_letter_spacing(-0.01);
    kit::draw_text_clipped(&painter, pos2(left, subtitle_top - name.line_height()), &game.name, &name, max_width);
    parts::draw_player_count(&painter, pos2(left, subtitle_top), game.players, &subtitle, max_width);

    let play = Rect::from_center_size(pos2(rect.right() - 36.0, rect.bottom() - 36.0), vec2(40.0, 40.0));
    if hover > 0.01 && parts::draw_play_dot(ui, id.with("play"), play, hover) {
        return Some(TileAction::Play);
    }

    response.clicked().then_some(TileAction::Open)
}
