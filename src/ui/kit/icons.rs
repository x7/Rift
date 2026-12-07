use std::collections::HashMap;
use std::sync::Mutex;

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, TextureOptions, pos2, vec2};

use super::*;

const ICON_PATHS: &[(&str, &str)] = &[
    ("home", r#"<path d="M3 10.5 12 3l9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h4v-6h4v6h4a1 1 0 0 0 1-1V9.5"/>"#),
    (
        "grid",
        r#"<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>"#,
    ),
    ("terminal", r#"<rect x="2.5" y="4" width="19" height="16" rx="2.5"/><path d="m7 10 3 2.5L7 15"/><path d="M13 15h4"/>"#),
    (
        "sliders",
        r#"<path d="M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1"/><circle cx="15" cy="6" r="2"/><circle cx="9" cy="12" r="2"/><circle cx="17" cy="18" r="2"/>"#,
    ),
    ("play", r#"<path d="M7 4.8v14.4a1 1 0 0 0 1.53.85l11.4-7.2a1 1 0 0 0 0-1.7L8.53 3.95A1 1 0 0 0 7 4.8z"/>"#),
    ("stop", r#"<rect x="6" y="6" width="12" height="12" rx="2.5"/>"#),
    ("folder", r#"<path d="M3 7.5A2.5 2.5 0 0 1 5.5 5H9l2 2h7.5A2.5 2.5 0 0 1 21 9.5v8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z"/>"#),
    ("trash", r#"<path d="M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3"/>"#),
    ("edit", r#"<path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z"/>"#),
    ("plus", r#"<path d="M12 5v14M5 12h14"/>"#),
    ("arrow-left", r#"<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>"#),
    ("chevron-left", r#"<path d="m15 18-6-6 6-6"/>"#),
    ("chevron-down", r#"<path d="m6 9 6 6 6-6"/>"#),
    ("log-out", r#"<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m16 17 5-5-5-5"/><path d="M21 12H9"/>"#),
    ("thumbs-up", r#"<path d="M7 10v12"/><path d="M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z"/>"#),
    ("eye", r#"<path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>"#),
    ("heart", r#"<path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/>"#),
    ("refresh", r#"<path d="M3 12a9 9 0 0 1 15-6.7L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-15 6.7L3 16"/><path d="M8 16H3v5"/>"#),
    ("wifi", r#"<path d="M12 20h.01"/><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M5 12.86a10 10 0 0 1 14 0"/><path d="M8.5 16.43a5 5 0 0 1 7 0"/>"#),
    ("activity", r#"<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>"#),
    ("smartphone", r#"<rect x="5" y="2" width="14" height="20" rx="2"/><path d="M12 18h.01"/>"#),
    ("chevron-right", r#"<path d="m9 6 6 6-6 6"/>"#),
    ("x", r#"<path d="M18 6 6 18M6 6l12 12"/>"#),
    ("user", r#"<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>"#),
    ("check", r#"<path d="m5 12 5 5 9-10"/>"#),
    ("search", r#"<circle cx="11" cy="11" r="7"/><path d="m20 20-4-4"/>"#),
    ("down", r#"<path d="m6 9 6 6 6-6"/>"#),
    ("up", r#"<path d="m6 15 6-6 6 6"/>"#),
    ("more", r#"<circle cx="5" cy="12" r="1.6"/><circle cx="12" cy="12" r="1.6"/><circle cx="19" cy="12" r="1.6"/>"#),
    (
        "copy",
        r#"<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/>"#,
    ),
    ("external", r#"<path d="M14 4h6v6"/><path d="M20 4 11 13"/><path d="M19 14v4.5a1.5 1.5 0 0 1-1.5 1.5h-12A1.5 1.5 0 0 1 4 18.5v-12A1.5 1.5 0 0 1 5.5 5H10"/>"#),
    ("server", r#"<rect x="3.5" y="4" width="17" height="7" rx="2"/><rect x="3.5" y="13" width="17" height="7" rx="2"/><path d="M7.5 7.5h.01M7.5 16.5h.01"/>"#),
    ("image", r#"<rect x="3" y="4" width="18" height="16" rx="2.5"/><circle cx="9" cy="10" r="1.8"/><path d="m21 16-5-5-9 9"/>"#),
    ("cube", r#"<path d="M21 8 12 3 3 8v8l9 5 9-5z"/><path d="m3 8 9 5 9-5M12 13v8"/>"#),
    ("layers", r#"<path d="m12 3 9 5-9 5-9-5z"/><path d="m3 13 9 5 9-5"/>"#),
    ("info", r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>"#),
    ("alert", r#"<path d="M12 3 2 20h20z"/><path d="M12 10v4M12 17h.01"/>"#),
    ("globe", r#"<circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3a14 14 0 0 1 0 18a14 14 0 0 1 0-18z"/>"#),
    ("users", r#"<circle cx="9" cy="8" r="3.5"/><path d="M3 20a6 6 0 0 1 12 0"/><path d="M16 4.5a3.5 3.5 0 0 1 0 7"/><path d="M18 14.5a6 6 0 0 1 3 5.5"/>"#),
    ("person", r#"<circle cx="12" cy="4.5" r="1.8"/><path d="M5 8.5l7 1.5 7-1.5M12 10v4.5M9 21l3-6.5 3 6.5"/>"#),
    ("power", r#"<path d="M12 3v9"/><path d="M6.4 6.6a8 8 0 1 0 11.2 0"/>"#),
    ("cloud", r#"<path d="M7 18a4.5 4.5 0 0 1-.6-8.96A6 6 0 0 1 18 9.5a4.25 4.25 0 0 1-.5 8.5z"/>"#),
    ("compass", r#"<circle cx="12" cy="12" r="9"/><path d="m15.5 8.5-2 5-5 2 2-5z"/>"#),
    ("star", r#"<path d="M12 3.5l2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8-4.3-4.1 5.9-.9z"/>"#),
    ("star-fill", r#"<path d="M12 3.5l2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8-4.3-4.1 5.9-.9z"/>"#),
    ("download", r#"<path d="M12 4v11"/><path d="m7 10 5 5 5-5"/><path d="M5 20h14"/>"#),
    ("link", r#"<path d="M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1 1"/><path d="M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1-1"/>"#),
    ("tb-min", r#"<path d="M2 6h8"/>"#),
    ("tb-max", r#"<rect x="2.5" y="2.5" width="7" height="7" rx="1"/>"#),
    ("tb-close", r#"<path d="M3 3l6 6M9 3l-6 6"/>"#),
];

const FILLED_ICONS: &[&str] = &["play", "stop", "more", "star-fill"];

#[derive(Clone, PartialEq, Eq, Hash)]
struct IconKey {
    name: &'static str,
    pixel_size: u32,
    stroke: u32,
}

static ICON_CACHE: Mutex<Option<HashMap<IconKey, TextureHandle>>> = Mutex::new(None);

fn icon_svg(name: &str, pixels: u32, stroke: f32) -> String {
    let path = ICON_PATHS.iter().find(|(icon_name, _)| *icon_name == name).map(|(_, svg_path)| *svg_path).unwrap_or("");
    let view = match name.starts_with("tb-") {
        true => 12,
        false => 24,
    };
    let paint = match FILLED_ICONS.contains(&name) {
        true => r##"fill="#fff" stroke="none""##.to_string(),
        false => format!(r##"fill="none" stroke="#fff" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round""##),
    };

    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{pixels}" height="{pixels}" viewBox="0 0 {view} {view}" {paint}>{path}</svg>"#)
}

pub fn rasterize(name: &str, pixels: u32, stroke: f32) -> egui::ColorImage {
    render_svg(&icon_svg(name, pixels, stroke), pixels)
}

pub fn render_svg(svg: &str, pixels: u32) -> egui::ColorImage {
    let blank = egui::ColorImage::new([pixels as usize, pixels as usize], vec![Color32::TRANSPARENT; (pixels * pixels) as usize]);
    let tree = match resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default()) {
        Ok(tree) => tree,
        Err(_) => return blank,
    };

    let mut pixmap = match resvg::tiny_skia::Pixmap::new(pixels, pixels) {
        Some(pixmap) => pixmap,
        None => return blank,
    };

    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());

    egui::ColorImage::from_rgba_premultiplied([pixels as usize, pixels as usize], pixmap.data())
}

fn icon_texture(context: &egui::Context, name: &'static str, pixels: u32, stroke: f32) -> TextureHandle {
    let key = IconKey { name, pixel_size: pixels, stroke: (stroke * 100.0) as u32 };
    let mut cache = ICON_CACHE.lock().unwrap();
    let map = cache.get_or_insert_with(HashMap::new);
    if let Some(cached) = map.get(&key) {
        return cached.clone();
    }

    let texture = context.load_texture(format!("icon-{name}-{pixels}-{}", key.stroke), rasterize(name, pixels, stroke), TextureOptions::LINEAR);
    map.insert(key, texture.clone());

    texture
}

pub fn draw_icon_with_stroke(painter: &Painter, name: &'static str, center: Pos2, size: f32, color: Color32, stroke: f32) {
    let pixels_per_point = painter.ctx().pixels_per_point();
    let pixels = (size * pixels_per_point).round().max(1.0) as u32;
    let texture = icon_texture(painter.ctx(), name, pixels, stroke);
    let side = pixels as f32 / pixels_per_point;
    let snapped_corner = pos2((center.x - side / 2.0) * pixels_per_point, (center.y - side / 2.0) * pixels_per_point).round() / pixels_per_point;
    let rect = Rect::from_min_size(snapped_corner, vec2(side, side));
    painter.image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), color);
}

pub fn draw_icon(painter: &Painter, name: &'static str, center: Pos2, size: f32, color: Color32) {
    let stroke = match name.starts_with("tb-") {
        true => 1.3,
        false => 1.7,
    };
    draw_icon_with_stroke(painter, name, center, size, color, stroke);
}

pub fn draw_spinner_with_ring(painter: &Painter, center: Pos2, size: f32, color: Color32, ring: Color32) {
    let time = painter.ctx().input(|input| input.time) as f32;
    let ring_radius = size / 2.0 - 1.0;
    painter.circle_stroke(center, ring_radius, Stroke::new(2.0, ring));

    let start = (time / 0.8).fract() * std::f32::consts::TAU - std::f32::consts::FRAC_PI_4 * 3.0;
    let points: Vec<Pos2> = (0..=16)
        .map(|index| {
            let angle = start + index as f32 / 16.0 * std::f32::consts::FRAC_PI_2;

            center + vec2(angle.cos(), angle.sin()) * ring_radius
        })
        .collect();
    painter.add(Shape::line(points, Stroke::new(2.0, color)));
    painter.ctx().request_repaint();
}

pub fn draw_spinner(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    draw_spinner_with_ring(painter, center, size, color, rgba(255, 255, 255, 0.25));
}

const LOGO_SVG: &str = r##"<rect width="24" height="24" rx="7" fill="#4fd1a5"/><path d="M9.2 5h3.1l-2.5 14H6.7zM14.7 5h3.1l-2.5 14h-3.1z" fill="#061d15"/>"##;

pub fn render_logo(pixels: u32) -> egui::ColorImage {
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{pixels}" height="{pixels}" viewBox="0 0 24 24">{LOGO_SVG}</svg>"#);

    render_svg(&svg, pixels)
}
