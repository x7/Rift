use egui::{Id, Pos2, Rect, Ui, pos2, vec2};
use serde_json::Value;

use crate::App;
use crate::client::Os;
use crate::ui::kit::{self, ButtonKind, DIM, LINE, TEXT, button, text_style};
use crate::views::parts::{self, draw_wrapped_text};
use crate::views::settings::draw_section_title;

pub(super) fn draw_flags_panel(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let mut y = position.y + draw_section_title(ui, position, "Fast flags");
    let note = match app.os {
        Os::Linux => "Engine tweaks Sober passes to Roblox on start. Bad flags can break things, pull them if a game acts up.",
        _ => "Engine tweaks Roblox reads on start. Bad flags can break things, pull them if a game acts up.",
    };
    y += draw_wrapped_text(ui, pos2(position.x, y), width, note, &text_style(12.5, 400, DIM)) + 10.0;

    let mut remove = None;
    for (key, value) in &app.flags {
        if draw_flag_row(ui, pos2(position.x, y), width, key, value) {
            remove = Some(key.clone());
        }

        y += 36.0;
    }

    if let Some(key) = remove {
        app.edit_flags(|flags| {
            flags.remove(&key);
        });
    }

    y += 12.0;
    y = draw_flag_adder(app, ui, pos2(position.x, y), width);

    y - position.y
}

fn draw_flag_row(ui: &Ui, position: Pos2, width: f32, key: &str, value: &Value) -> bool {
    let painter = ui.painter();
    let middle = position.y + 18.0;
    let mono_style = text_style(12.5, 400, TEXT).as_monospace();
    let value_text = value.to_string();
    let value_width = kit::text_width(ui.ctx(), &value_text, &mono_style.with_color(kit::ACCENT));
    kit::draw_text_clipped(painter, pos2(position.x, middle - mono_style.line_height() / 2.0), key, &mono_style, width - value_width - 56.0);
    kit::draw_text_right_aligned(painter, position.x + width - 38.0, middle - mono_style.line_height() / 2.0, &value_text, &mono_style.with_color(kit::ACCENT));
    kit::draw_divider(painter, position.y + 35.0, position.x, position.x + width, LINE);

    let x = Rect::from_center_size(pos2(position.x + width - 13.0, middle), vec2(26.0, 26.0));

    kit::icon_button(ui, Id::new("flagDel").with(key), x, "x", 13.0).clicked()
}

fn draw_flag_adder(app: &mut App, ui: &mut Ui, position: Pos2, width: f32) -> f32 {
    let add_button = button(ButtonKind::Accent, "Add").icon("plus");
    let button_width = add_button.measured_width(ui.ctx());
    let field_width = (width - button_width - 16.0) / 2.0;

    let key = Rect::from_min_size(position, vec2(field_width, 34.0));
    let key_field = kit::TextField { monospace: true, ..kit::text_field(&mut app.flag_key, "DFIntTaskSchedulerTargetFps") };
    kit::text_input(ui, Id::new("flagKey"), key, key_field);

    let value = Rect::from_min_size(pos2(key.right() + 8.0, position.y), vec2(field_width, 34.0));
    let value_field = kit::TextField { monospace: true, ..kit::text_field(&mut app.flag_value, "240") };
    let response = kit::text_input(ui, Id::new("flagVal"), value, value_field);

    let (add, button_rect) = kit::draw_button(ui, Id::new("flagAdd"), pos2(value.right() + 8.0, position.y), &add_button);
    if add.clicked() || parts::enter_pressed(&response) {
        app.add_flag();
    }

    button_rect.bottom()
}

pub fn parse_flag_value(raw: &str) -> Value {
    if let Ok(boolean) = raw.parse::<bool>() {
        return Value::Bool(boolean);
    }

    if let Ok(integer) = raw.parse::<i64>() {
        return Value::from(integer);
    }

    Value::String(raw.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guesses_flag_types() {
        assert_eq!(parse_flag_value("true"), Value::Bool(true));
        assert_eq!(parse_flag_value("240"), Value::from(240));
        assert_eq!(parse_flag_value("vulkan"), Value::String("vulkan".into()));
    }
}
