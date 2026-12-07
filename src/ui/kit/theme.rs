use egui::Color32;

pub const BACKGROUND: Color32 = Color32::from_rgb(0x0e, 0x11, 0x12);

pub const SURFACE: Color32 = Color32::from_rgb(0x14, 0x18, 0x19);

pub const SURFACE_2: Color32 = Color32::from_rgb(0x1a, 0x1f, 0x21);

pub const SURFACE_3: Color32 = Color32::from_rgb(0x23, 0x29, 0x2b);

pub const LINE: Color32 = Color32::from_rgb(0x1f, 0x25, 0x27);

pub const LINE_2: Color32 = Color32::from_rgb(0x2d, 0x34, 0x36);

pub const TEXT: Color32 = Color32::from_rgb(0xe7, 0xec, 0xea);

pub const MUTED: Color32 = Color32::from_rgb(0x8e, 0x99, 0x96);

pub const DIM: Color32 = Color32::from_rgb(0x5f, 0x6a, 0x67);

pub const ACCENT: Color32 = Color32::from_rgb(0x4f, 0xd1, 0xa5);

pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x6a, 0xdc, 0xb5);

pub const ON_ACCENT: Color32 = Color32::from_rgb(0x06, 0x1d, 0x15);

pub const OK: Color32 = Color32::from_rgb(0x4f, 0xd1, 0xa5);

pub const WARNING: Color32 = Color32::from_rgb(0xe8, 0xb8, 0x5c);

pub const ERROR: Color32 = Color32::from_rgb(0xec, 0x6a, 0x5e);

pub const WHITE: Color32 = Color32::WHITE;

pub const RADIUS: u8 = 9;

pub const RADIUS_LARGE: u8 = 14;

pub const BASE_FONT_SIZE: f32 = 13.5;

pub const LINE_HEIGHT: f32 = 1.45;

pub fn rgba(red: u8, green: u8, blue: u8, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(red, green, blue, (alpha * 255.0).round() as u8)
}

pub fn accent_line() -> Color32 {
    rgba(79, 209, 165, 0.45)
}

pub fn mix_colors(from: Color32, to: Color32, amount: f32) -> Color32 {
    from.lerp_to_gamma(to, amount.clamp(0.0, 1.0))
}

pub fn with_alpha(color: Color32, factor: f32) -> Color32 {
    color.gamma_multiply(factor)
}
