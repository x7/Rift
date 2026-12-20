use egui::{Id, Pos2, Rect, Ui, pos2, vec2};

use crate::App;
use crate::roblox::games::Game;
use crate::ui::images::Art;
use crate::ui::kit::{self, ACCENT, LINE, LINE_2, SURFACE_2, TEXT, rgba, text_style};
use crate::views::parts;

pub(super) fn draw_gallery(app: &mut App, ui: &Ui, rect: Rect, game: &Game) -> f32 {
    let (shots, mut shot) = match app.game_page.as_ref() {
        Some(page) => (page.screenshots.clone(), page.screenshot_index.min(page.screenshots.len().saturating_sub(1))),
        None => return 0.0,
    };

    let painter = ui.painter().clone();
    let texture = shots.get(shot).and_then(|url| app.images.texture_for_url(url)).map(|handle| (handle.id(), handle.size()));
    match texture {
        Some((id, size)) => {
            let uv = kit::cover_uv_rect([size[0] as u32, size[1] as u32], rect.size());
            painter.add(egui::epaint::RectShape::filled(rect, kit::RADIUS_LARGE, kit::WHITE).with_texture(id, uv));
        }
        None => parts::draw_game_art(app, &painter, rect, kit::RADIUS_LARGE, game, Art::Banner),
    }

    painter.rect_stroke(rect, kit::RADIUS_LARGE, egui::Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
    if shots.len() < 2 {
        return rect.height();
    }

    shot = draw_gallery_arrows(ui, rect, shot, shots.len());
    let strip_top = rect.bottom() + 12.0;
    shot = draw_thumbnail_strip(app, ui, pos2(rect.left(), strip_top), rect.width(), &shots, shot);
    if let Some(page) = app.game_page.as_mut() {
        page.screenshot_index = shot;
    }

    strip_top + 54.0 - rect.top()
}

fn draw_gallery_arrows(ui: &Ui, rect: Rect, shot: usize, length: usize) -> usize {
    let painter = ui.painter();
    let label = format!("{} / {length}", shot + 1);
    let style = text_style(12.0, 600, TEXT);
    let width = kit::text_width(ui.ctx(), &label, &style) + 20.0;
    let pill = Rect::from_min_size(pos2(rect.right() - 14.0 - width, rect.bottom() - 14.0 - 24.0), vec2(width, 24.0));
    kit::round_rect(painter, pill, 12, rgba(14, 17, 18, 0.75), None);
    kit::draw_text_centered(painter, pill.center(), &label, &style);

    if !ui.rect_contains_pointer(rect) {
        return shot;
    }

    let previous = Rect::from_center_size(pos2(rect.left() + 30.0, rect.center().y), vec2(38.0, 38.0));
    let next = Rect::from_center_size(pos2(rect.right() - 30.0, rect.center().y), vec2(38.0, 38.0));
    if parts::draw_round_icon_button(ui, Id::new("shotPrev"), previous, "chevron-left", false) {
        return (shot + length - 1) % length;
    }

    if parts::draw_round_icon_button(ui, Id::new("shotNext"), next, "chevron-right", false) {
        return (shot + 1) % length;
    }

    shot
}

fn draw_thumbnail_strip(app: &mut App, ui: &Ui, position: Pos2, width: f32, shots: &[String], shot: usize) -> usize {
    let (thumb_width, thumb_height) = (96.0, 54.0);
    let fit = (((width + 8.0) / (thumb_width + 8.0)).floor() as usize).max(1);
    let painter = ui.painter().clone();
    let mut picked = shot;
    let first = first_visible_thumbnail(shot, fit);

    for (index, url) in shots.iter().enumerate().skip(first).take(fit) {
        let slot = (index - first) as f32;
        let rect = Rect::from_min_size(pos2(position.x + slot * (thumb_width + 8.0), position.y), vec2(thumb_width, thumb_height));
        let response = kit::interact_rect(ui, Id::new("shot").with(index), rect);
        match app.images.texture_for_url(url).map(|texture| (texture.id(), texture.size())) {
            Some((id, size)) => {
                let uv = kit::cover_uv_rect([size[0] as u32, size[1] as u32], rect.size());
                painter.add(egui::epaint::RectShape::filled(rect, kit::RADIUS, kit::WHITE).with_texture(id, uv));
            }
            None => kit::round_rect(&painter, rect, kit::RADIUS, SURFACE_2, None),
        }

        let stroke = match (index == shot, response.hovered()) {
            (true, _) => egui::Stroke::new(2.0, ACCENT),
            (false, true) => egui::Stroke::new(1.0, LINE_2),
            _ => egui::Stroke::new(1.0, LINE),
        };
        painter.rect_stroke(rect, kit::RADIUS, stroke, egui::StrokeKind::Inside);
        if index != shot && !response.hovered() {
            painter.rect_filled(rect, kit::RADIUS, rgba(14, 17, 18, 0.4));
        }

        if response.clicked() {
            picked = index;
        }
    }

    picked
}

fn first_visible_thumbnail(shot: usize, fit: usize) -> usize {
    (shot + 1).saturating_sub(fit.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_current_shot_in_the_strip() {
        for shots in 1..=10 {
            for fit in 1..=6 {
                for shot in 0..shots {
                    let first = first_visible_thumbnail(shot, fit);
                    assert!((first..first + fit).contains(&shot), "shot {shot} of {shots} hidden with {fit} slots");
                }
            }
        }

        assert_eq!(first_visible_thumbnail(2, 5), 0);
        assert_eq!(first_visible_thumbnail(7, 5), 3);
    }
}
