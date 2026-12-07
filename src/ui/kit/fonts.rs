use std::sync::Arc;

use egui::FontFamily;

use super::*;

pub(super) fn font_family(style: &Style) -> &'static str {
    if style.monospace {
        return "mono";
    }

    match style.weight {
        weight if weight >= 800 => "w800",
        weight if weight >= 700 => "w700",
        weight if weight >= 600 => "w600",
        weight if weight >= 500 => "w500",
        _ => "w400",
    }
}

const FONTS: &[(&str, &[u8])] = &[
    ("w400", include_bytes!("../../../assets/fonts/figtree-400.ttf")),
    ("w500", include_bytes!("../../../assets/fonts/figtree-500.ttf")),
    ("w600", include_bytes!("../../../assets/fonts/figtree-600.ttf")),
    ("w700", include_bytes!("../../../assets/fonts/figtree-700.ttf")),
    ("w800", include_bytes!("../../../assets/fonts/figtree-800.ttf")),
    ("mono", include_bytes!("../../../assets/fonts/mono.ttf")),
];

const BASELINE_SHIFT: f32 = 0.14;

pub fn install_fonts(context: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    let fallback: Vec<String> = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();

    for (name, bytes) in FONTS {
        let tweak = egui::FontTweak { y_offset_factor: BASELINE_SHIFT, ..Default::default() };
        let data = match *name {
            "mono" => egui::FontData::from_static(bytes),
            _ => egui::FontData::from_static(bytes).tweak(tweak),
        };
        defs.font_data.insert(name.to_string(), Arc::new(data));
        let mut chain = vec![name.to_string()];
        chain.extend(fallback.iter().cloned());
        defs.families.insert(FontFamily::Name((*name).into()), chain);
    }

    defs.families.get_mut(&FontFamily::Proportional).map(|family_list| family_list.insert(0, "w400".to_string()));
    defs.families.get_mut(&FontFamily::Monospace).map(|family_list| family_list.insert(0, "mono".to_string()));
    context.set_fonts(defs);
}
