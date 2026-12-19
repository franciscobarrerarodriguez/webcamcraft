mod artwork;
mod camera;
mod logger;
mod menu_bar;
mod proto;
#[cfg(test)]
mod test_support;
mod ui;
mod usb;

use std::process::ExitCode;
use std::time::Instant;

use logger::StderrLogger;
use ui::WebcamCraftApp;

fn main() -> ExitCode {
    let started = Instant::now();
    StderrLogger::init();
    let outcome = if menu_bar::is_requested() {
        menu_bar::run().map_err(|error| error.to_string())
    } else {
        run_window(started).map_err(|error| error.to_string())
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            log::error!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run_window(started: Instant) -> eframe::Result {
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
