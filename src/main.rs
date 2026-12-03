#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod audio;
pub mod core;
pub mod i18n;
pub mod storage;
pub mod ui;

use std::path::PathBuf;
use eframe::egui::Vec2;
use ui::BrainWorkshopApp;

const APP_ICON_PNG: &[u8] = include_bytes!("../brain.png");

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!(
        "Starting Brain Workshop v{}...",
        env!("CARGO_PKG_VERSION")
    );

    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let data_dir = current_dir.join("data");
    let res_dir = current_dir.join("res");

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size(Vec2::new(1120.0, 780.0))
        .with_min_inner_size(Vec2::new(1080.0, 720.0))
        .with_title("Brain Workshop");

    if let Ok(icon_data) = eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon_data));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Brain Workshop",
        native_options,
        Box::new(move |cc| {
            Ok(Box::new(BrainWorkshopApp::new(cc, data_dir, res_dir)))
        }),
    )
}
