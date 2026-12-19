mod camera;
mod logger;
mod proto;
mod ui;
mod usb;

use std::time::Instant;

use logger::StderrLogger;
use ui::WebcamCraftApp;

fn main() -> eframe::Result {
    let started = Instant::now();
    StderrLogger::init();
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("WebcamCraft")
            .with_inner_size([380.0, 780.0])
            .with_min_inner_size([340.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "WebcamCraft",
        options,
        Box::new(move |creation| Ok(Box::new(WebcamCraftApp::new(creation, started)))),
    )
}
