#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dsp;
mod presets;
mod tray;
mod ui;

use app::SoundDriveApp;
use eframe::egui;
use std::path::PathBuf;
use ui::theme::{configure_theme, MIN_WINDOW_HEIGHT, MIN_WINDOW_WIDTH, WINDOW_HEIGHT, WINDOW_WIDTH};

fn parse_screenshot_arg() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}

/// Generates a 64x64 black-and-white Windows taskbar/window icon from `SoundDrive.png`.
fn build_app_icon() -> egui::IconData {
    let size = 64u32;
    let rgba = ui::icons::build_brand_badge_rgba(size);
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

fn main() -> eframe::Result<()> {
    let screenshot_path = parse_screenshot_arg();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
        .with_min_inner_size([MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT])
        .with_decorations(true)
        .with_resizable(true)
        .with_icon(build_app_icon())
        .with_title("SoundDrive");

    if screenshot_path.is_some() {
        viewport = viewport
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnBottom);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "SoundDrive",
        options,
        Box::new(|cc| {
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
            configure_theme(&cc.egui_ctx);
            Ok(Box::new(SoundDriveApp::new(cc, screenshot_path)))
        }),
    )
}
