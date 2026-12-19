use egui::{Checkbox, Slider, Ui};

use super::widgets::{section, segmented};
use crate::camera::{CameraCommand, CameraLink, CameraState, ImageControlState, ImageSettings};
use crate::proto::{Command, ControlStyle, ImageControl, RunState};

#[derive(Default)]
pub(crate) struct ImageTab {
    requested: bool,
}

impl ImageTab {
    pub(crate) fn show(&mut self, link: &CameraLink, state: &CameraState, ui: &mut Ui) {
        if !state.is_connected() {
            self.requested = false;
            ui.weak("Connect the camera to adjust the picture.");
            return;
        }
        if state.image == ImageSettings::NotLoaded && !self.requested {
            self.requested = true;
            link.send(CameraCommand::LoadImageSettings);
        }
        show_camera_picture(link, state, ui);
        match &state.image {
            ImageSettings::Loaded(controls) => show_controls(controls, link, ui),
            ImageSettings::Loading | ImageSettings::NotLoaded => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.weak("Reading picture controls…");
                });
            }
            ImageSettings::Unavailable(reason) => {
                ui.weak(reason.as_str());
            }
        }
    }
}

fn show_camera_picture(link: &CameraLink, state: &CameraState, ui: &mut Ui) {
    section(ui, "Camera");
    let awake = state.run_state == Some(RunState::Awake);
    if !awake {
        ui.weak("Wake the camera to change HDR, face exposure and mirror.");
    }
    ui.add_enabled_ui(awake, |ui| {
        let toggles = [
            ("HDR", state.hdr, Command::Hdr as fn(bool) -> Command),
            ("Face exposure", state.face_exposure, Command::FaceExposure),
            ("Mirror", state.mirror, Command::Mirror),
        ];
        for (label, current, command) in toggles {
            let mut enabled = current.unwrap_or(false);
            let checkbox = Checkbox::new(&mut enabled, label).indeterminate(current.is_none());
            if ui.add(checkbox).changed() {
                link.send(CameraCommand::Send(command(enabled)));
            }
        }
    });
}

fn show_controls(controls: &[ImageControlState], link: &CameraLink, ui: &mut Ui) {
    section(ui, "Picture");
    let auto_on = |control: ImageControl| {
        controls
            .iter()
            .find(|entry| entry.control == control)
            .is_some_and(|entry| control.is_on(entry.value))
    };
    for entry in controls {
        let gated = entry.control.auto_partner().is_some_and(auto_on);
        ui.add_enabled_ui(!gated, |ui| {
            if let Some(value) = show_control(entry, ui) {
                link.send(CameraCommand::SetImageControl(entry.control, value));
            }
        });
    }
    ui.add_space(10.0);
    if ui.button("Reset to defaults").clicked() {
        link.send(CameraCommand::ResetImageSettings);
    }
}

fn show_control(entry: &ImageControlState, ui: &mut Ui) -> Option<i32> {
    let control = entry.control;
    match control.style() {
        ControlStyle::Toggle => {
            let mut enabled = control.is_on(entry.value);
            ui.checkbox(&mut enabled, control.label())
                .changed()
                .then(|| control.switch_value(enabled, entry.step))
        }
        ControlStyle::Choice(options) => {
            ui.horizontal(|ui| {
                ui.label(control.label());
                segmented(ui, Some(entry.value), options)
            })
            .inner
        }
        ControlStyle::Slider => {
            let mut value = entry.value;
            let slider = Slider::new(&mut value, entry.min..=entry.max.max(entry.min))
                .step_by(f64::from(entry.step))
                .text(control.label());
            ui.add(slider).changed().then_some(value)
        }
    }
}
