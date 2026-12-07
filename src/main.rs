#![cfg_attr(windows, windows_subsystem = "windows")]

mod accounts;
mod app;
mod client;
mod overlays;
mod roblox;
mod shell;
mod ui;
mod views;

pub use app::App;

use std::sync::Arc;

use crate::roblox::links;
use crate::ui::kit;

fn window_icon() -> egui::IconData {
    let image = kit::render_logo(128);
    let rgba = image.pixels.iter().flat_map(|pixel| pixel.to_srgba_unmultiplied()).collect();

    egui::IconData { rgba, width: 128, height: 128 }
}

fn main() -> eframe::Result {
    let pending = std::env::args().skip(1).find(|arg| links::is_roblox_link(arg));

    let viewport = egui::ViewportBuilder::default()
        .with_title("Rift")
        .with_app_id("rift")
        .with_inner_size([1240.0, 780.0])
        .with_min_inner_size([1000.0, 640.0])
        .with_decorations(false)
        .with_icon(Arc::new(window_icon()));
    let options = eframe::NativeOptions { viewport, ..Default::default() };

    eframe::run_native("Rift", options, Box::new(|creation_context| Ok(Box::new(App::new(creation_context, pending)))))
}
