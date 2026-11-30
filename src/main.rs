// No console window behind the app on Windows (release builds).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod export;
mod find;
mod formatting;
mod highlight;
mod i18n;
mod outline;
mod session;

use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;

fn icon() -> Option<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../assets/light_md.png")).ok()?;
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

fn main() -> Result<(), eframe::Error> {
    // Files given on the command line, as "Open with" from the file manager does.
    let files: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("light_md")
        .with_app_id("light_md")
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([480.0, 320.0])
        .with_drag_and_drop(true);
    if let Some(icon) = icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "light_md",
        options,
        Box::new(move |cc| Ok(Box::new(app::LightMd::new(cc, files)))),
    )
}
