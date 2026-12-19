use std::process::Command;
use std::thread;
use std::time::Instant;

use egui::{Align, Button, Color32, Label, Layout, RichText, ScrollArea, Sense, Ui, vec2};

use super::console_tab::ConsoleTab;
use super::image_tab::ImageTab;
use super::tab::Tab;
use crate::camera::{CameraCommand, CameraLink, CameraState, Connection};
use crate::proto::{self, RunState};

const CONNECTED: Color32 = Color32::from_rgb(0x3D, 0xD6, 0x8C);
const SEARCHING: Color32 = Color32::from_rgb(0xF2, 0xB1, 0x34);
const FAILED: Color32 = Color32::from_rgb(0xF0, 0x5D, 0x5E);
const FIRMWARE_PAGE: &str = "https://www.obsbot.com/download/obsbot-tiny-2";

pub(crate) struct WebcamCraftApp {
    console: ConsoleTab,
    image: ImageTab,
    link: CameraLink,
    started: Option<Instant>,
    tab: Tab,
}

impl WebcamCraftApp {
    fn header(&mut self, state: &CameraState, ui: &mut Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let (color, title) = match &state.connection {
                Connection::Connected { model } => (CONNECTED, (*model).to_owned()),
                Connection::Failed(_) => (FAILED, "Camera unavailable".to_owned()),
                Connection::Searching => (SEARCHING, "Looking for camera…".to_owned()),
            };
            let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            ui.painter().circle_filled(dot.center(), 5.0, color);
            ui.label(RichText::new(title).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let asleep = state.run_state == Some(RunState::Asleep);
                let (label, next) = if asleep {
                    ("Wake", RunState::Awake)
                } else {
                    ("Sleep", RunState::Asleep)
                };
                let button = ui
                    .add_enabled(state.is_connected(), Button::new(label))
                    .on_hover_text("Put the camera to sleep or wake it up");
                if button.clicked() {
                    self.link
                        .send(CameraCommand::Send(proto::Command::RunState(next)));
                }
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for tab in Tab::ALL {
                ui.selectable_value(&mut self.tab, tab, tab.label());
            }
        });
        ui.add_space(4.0);
    }

    pub(crate) fn new(creation: &eframe::CreationContext<'_>, started: Instant) -> Self {
        creation.egui_ctx.global_style_mut(|style| {
            style.spacing.item_spacing = vec2(8.0, 6.0);
            style.spacing.button_padding = vec2(10.0, 5.0);
            style.spacing.slider_width = 190.0;
            style.interaction.selectable_labels = false;
        });
        let context = creation.egui_ctx.clone();
        Self {
            console: ConsoleTab::default(),
            image: ImageTab::default(),
            link: CameraLink::spawn(move || context.request_repaint()),
            started: Some(started),
            tab: Tab::default(),
        }
    }
}

impl eframe::App for WebcamCraftApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if let Some(started) = self.started.take() {
            log::info!(
                "first frame {} ms after launch",
                started.elapsed().as_millis()
            );
            crate::menu_bar::launch_helper();
        }
        let state = self.link.snapshot();
        egui::Panel::top("header")
            .resizable(false)
            .show(ui, |ui| self.header(&state, ui));
        show_footer(&state, ui);
        egui::CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.add_enabled_ui(state.is_connected(), |ui| match self.tab {
                    Tab::Console => self.console.show(&self.link, &state, ui),
                    Tab::Image => self.image.show(&self.link, &state, ui),
                });
            });
        });
    }
}

fn show_footer(state: &CameraState, ui: &mut Ui) -> egui::Response {
    egui::Panel::bottom("footer")
        .resizable(false)
        .show(ui, |ui| footer(state, ui))
        .response
}

fn footer(state: &CameraState, ui: &mut Ui) {
    ui.add_space(2.0);
    let message = match (&state.connection, &state.last_error) {
        (Connection::Failed(reason), _) => Some((reason.as_str(), FAILED)),
        (_, Some(error)) => Some((error.as_str(), FAILED)),
        (Connection::Searching, None) => Some((
            "Plug the camera in over USB; it connects by itself.",
            SEARCHING,
        )),
        (Connection::Connected { .. }, None) => None,
    };
    let text = match message {
        Some((text, color)) => RichText::new(text).small().color(color),
        None => RichText::new("Ready").small().weak(),
    };
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(firmware) = state.firmware {
                let updates = ui
                    .small_button("Updates")
                    .on_hover_text("Open OBSBOT's Tiny 2 download page in your browser");
                if updates.clicked() {
                    open_in_browser(FIRMWARE_PAGE);
                }
                ui.label(RichText::new(format!("Firmware {firmware}")).small().weak());
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(Label::new(text).truncate());
            });
        });
    });
    ui.add_space(2.0);
}

fn open_in_browser(url: &'static str) {
    thread::spawn(move || {
        if let Err(error) = Command::new("/usr/bin/open").arg(url).status() {
            log::warn!("could not open {url}: {error}");
        }
    });
}

#[cfg(test)]
mod tests {
    use egui::{Pos2, RawInput, Rect};

    use super::show_footer;
    use crate::camera::{CameraState, Connection};
    use crate::proto::FirmwareVersion;

    const WINDOW: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(380.0, 780.0));
    const ONE_ROW: f32 = 48.0;
    const FRAMES: usize = 40;

    fn footer_heights(state: &CameraState) -> Vec<f32> {
        let ctx = egui::Context::default();
        (0..FRAMES)
            .map(|_| {
                let input = RawInput {
                    screen_rect: Some(WINDOW),
                    ..RawInput::default()
                };
                let mut height = 0.0;
                let mut output = ctx.run_ui(input, |ui| {
                    height = show_footer(state, ui).rect.height();
                    egui::CentralPanel::default().show(ui, |ui| ui.label("tabs"));
                });
                output.textures_delta.clear();
                height
            })
            .collect()
    }

    fn assert_one_steady_row(state: &CameraState) {
        let heights = footer_heights(state);
        let last = heights[heights.len() - 1];
        assert!(last < ONE_ROW, "footer grew to {last} px: {heights:?}");
        assert_eq!(heights[2], last, "footer height drifts: {heights:?}");
    }

    fn connected() -> CameraState {
        CameraState {
            connection: Connection::Connected {
                model: "OBSBOT Tiny 2",
            },
            firmware: Some(FirmwareVersion {
                build: 11,
                major: 6,
                minor: 0,
                patch: 4,
            }),
            ..CameraState::default()
        }
    }

    #[test]
    fn footer_stays_one_steady_row_with_the_firmware_shown() {
        assert_one_steady_row(&connected());
    }

    #[test]
    fn footer_stays_one_steady_row_with_a_long_error() {
        let state = CameraState {
            last_error: Some("camera protocol: reply does not match the request ".repeat(4)),
            ..connected()
        };
        assert_one_steady_row(&state);
    }

    #[test]
    fn footer_stays_one_steady_row_while_searching() {
        assert_one_steady_row(&CameraState::default());
    }
}
