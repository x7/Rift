use egui::{Color32, Id, Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::Game;
use crate::ui::images::Art;
use crate::ui::kit::{self, ACCENT, LINE_2, MUTED, TEXT, rgba, text_style};
use crate::views::parts;

const THUMBNAIL_COUNT: usize = 5;

fn trending(app: &App) -> Vec<Game> {
    let first = app.sorts.list.as_ref().and_then(|sorts| sorts.first());

    first.map(|sort| sort.games.iter().take(THUMBNAIL_COUNT).cloned().collect()).unwrap_or_default()
}

fn stage_label(app: &App, game: &Game, trending_games: &[Game]) -> String {
    if let Some(index) = trending_games.iter().position(|candidate| candidate.universe == game.universe) {
        return format!("#{} trending", index + 1);
    }

    let recent = app.store.recent.first().map(|recent_game| recent_game.universe);
    match recent == Some(game.universe) {
        true => "Last played".into(),
        false => "Selected".into(),
    }
}

pub(super) fn draw_stage(app: &mut App, ui: &mut Ui, rect: Rect) {
    let painter = ui.painter().clone();
    let game = match app.featured_game() {
        Some(game) => game,
        None => {
            parts::draw_card(ui, rect);
            kit::draw_spinner(&painter, rect.center(), 22.0, ACCENT);
            return;
        }
    };

    parts::draw_game_art(app, &painter, rect, kit::RADIUS_LARGE, &game, Art::Banner);
    let background = |alpha: f32| rgba(14, 17, 18, alpha);
    let shade = rect.shrink(0.5);
    kit::horizontal_gradient(&painter, shade, &[(0.0, background(0.92)), (0.42, background(0.55)), (0.75, background(0.05)), (1.0, background(0.15))]);
    kit::vertical_gradient(&painter, shade, &[(0.0, background(0.0)), (0.5, background(0.0)), (1.0, background(0.75))]);
    painter.rect_stroke(rect, kit::RADIUS_LARGE, egui::Stroke::new(1.0, kit::LINE), egui::StrokeKind::Inside);

    let left = rect.left() + 32.0;
    let max_width = (rect.width() * 0.6).max(320.0);
    let title = text_style(36.0, 800, TEXT).with_letter_spacing(-0.03).with_line_height(1.05);
    let title_galley = kit::galley_clip(ui.ctx(), &game.name, &title, max_width);
    let job = app.install_progress.as_ref().map(|shared_progress| shared_progress.lock().unwrap().clone());
    let extra = match job.is_some() {
        true => 18.0 + kit::line_height_for(12.0) + 10.0,
        false => 0.0,
    };

    let bottom = rect.bottom() - 30.0 - extra;
    let actions_top = bottom - 44.0;
    let meta_top = actions_top - 22.0 - kit::line_height_for(14.0);
    let title_top = meta_top - 6.0 - title.line_height();
    let label_top = title_top - 14.0 - 26.0;

    let trending_games = trending(app);
    draw_badge(&painter, pos2(left, label_top), &stage_label(app, &game, &trending_games));
    kit::draw_galley(&painter, pos2(left, title_top), title_galley, &title);
    draw_game_meta(&painter, pos2(left, meta_top), &game, max_width);
    let x = left + parts::draw_play_button(app, ui, pos2(left, actions_top), &game, 140.0) + 10.0;
    let x = parts::draw_game_buttons(app, ui, pos2(x, actions_top), &game);
    if parts::draw_round_icon_button(ui, Id::new("homeInfo"), Rect::from_min_size(pos2(x, actions_top), vec2(44.0, 44.0)), "info", false) {
        app.open_game(game.clone());
    }

    if let Some(progress) = job {
        parts::draw_progress_block(&painter, pos2(left, bottom + 18.0), max_width.min(360.0), &progress);
    }

    draw_thumbnails(app, ui, rect, &trending_games, game.universe);
}

fn draw_game_meta(painter: &egui::Painter, position: Pos2, game: &Game, max_width: f32) {
    let style = text_style(14.0, 500, Color32::from_rgb(0xc4, 0xcd, 0xca));
    let width = parts::draw_player_count(painter, position, game.players, &style, max_width);
    if game.creator.is_empty() {
        return;
    }

    let by = format!("by {}", game.creator);
    painter.circle_filled(pos2(position.x + width + 10.0, position.y + style.line_height() / 2.0), 1.5, MUTED);
    kit::draw_text_clipped(painter, pos2(position.x + width + 20.0, position.y), &by, &style.with_color(MUTED), max_width - width - 20.0);
}

fn draw_thumbnails(app: &mut App, ui: &Ui, stage: Rect, trending_games: &[Game], current: u64) {
    if stage.width() < 560.0 {
        return;
    }

    let size = 46.0;
    let mut x = stage.right() - 24.0 - trending_games.len() as f32 * (size + 8.0) + 8.0;
    let y = stage.bottom() - 24.0 - size;
    let painter = ui.painter().clone();

    for game in trending_games {
        let rect = Rect::from_min_size(pos2(x, y), vec2(size, size));
        let response = kit::interact_rect(ui, Id::new("thumb").with(game.universe), rect);
        let selected = game.universe == current;
        let lift = kit::hover_amount(ui, Id::new("thumbT").with(game.universe), response.hovered() || selected);
        let picture = rect.translate(vec2(0.0, -4.0 * lift));
        parts::draw_game_art(app, &painter, picture, kit::RADIUS, game, Art::Icon);

        let stroke = match selected {
            true => egui::Stroke::new(2.0, ACCENT),
            false => egui::Stroke::new(1.0, kit::with_alpha(TEXT, 0.18 + 0.3 * lift)),
        };
        painter.rect_stroke(picture, kit::RADIUS, stroke, egui::StrokeKind::Inside);
        if !selected {
            painter.rect_filled(picture, kit::RADIUS, rgba(14, 17, 18, 0.35 * (1.0 - lift)));
        }

        if response.clicked() {
            app.selected_game = Some(game.clone());
        }

        x += size + 8.0;
    }
}

fn draw_badge(painter: &egui::Painter, position: Pos2, label: &str) {
    let style = text_style(11.5, 700, TEXT).with_letter_spacing(0.02);
    let width = 12.0 + 6.0 + 7.0 + kit::text_width(painter.ctx(), label, &style) + 12.0;
    let rect = Rect::from_min_size(position, vec2(width, 26.0));
    kit::round_rect(painter, rect, 13, rgba(14, 17, 18, 0.7), Some(LINE_2));
    painter.circle_filled(pos2(rect.left() + 15.0, rect.center().y), 3.0, ACCENT);
    kit::draw_text_centered_vertically(painter, rect.left() + 25.0, rect.center().y, label, &style);
}
