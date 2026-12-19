use std::time::{Duration, Instant};

use egui::{Button, Slider, Ui, Vec2};

use super::joystick::{JoystickEvent, joystick};
use super::widgets::{section, segmented};
use crate::camera::{CameraCommand, CameraLink, CameraState, PRESET_SLOTS};
use crate::proto::{AiMode, Command, Fov, GimbalAngles, HumanFraming, TrackingSpeed};

const MAX_GIMBAL_SPEED: f32 = 60.0;
const SPEED_RESEND: Duration = Duration::from_millis(150);
const SPEED_EPSILON: f32 = 0.5;
const PITCH_SIGN: f32 = 1.0;
const YAW_SIGN: f32 = 1.0;

#[derive(Default)]
pub(crate) struct ConsoleTab {
    last_speed: Option<(Instant, GimbalAngles)>,
}

impl ConsoleTab {
    fn drive_gimbal(&mut self, event: JoystickEvent, link: &CameraLink, ui: &Ui) {
        match event {
            JoystickEvent::Held(deflection) => {
                let speed = stick_to_speed(deflection);
                let due = self.last_speed.is_none_or(|(sent_at, last)| {
                    sent_at.elapsed() >= SPEED_RESEND
                        || (speed.pitch - last.pitch).abs() > SPEED_EPSILON
                        || (speed.yaw - last.yaw).abs() > SPEED_EPSILON
                });
                if due {
                    link.send(CameraCommand::Send(Command::GimbalSpeed(speed)));
                    self.last_speed = Some((Instant::now(), speed));
                }
                ui.ctx().request_repaint_after(SPEED_RESEND);
            }
            JoystickEvent::Released => {
                link.send(CameraCommand::Send(Command::GimbalStop));
                self.last_speed = None;
            }
            JoystickEvent::Idle => {}
        }
    }

    pub(crate) fn show(&mut self, link: &CameraLink, state: &CameraState, ui: &mut Ui) {
        let send = |command: Command| link.send(CameraCommand::Send(command));
        tracking(&send, state, ui);
        scenes(&send, state, ui);
        presets(link, state, ui);
        section(ui, "View and gimbal");
        ui.vertical_centered(|ui| {
            let event = joystick(ui, ui.is_enabled());
            self.drive_gimbal(event, link, ui);
        });
        ui.add_space(6.0);
        let mut zoom = state.zoom;
        let slider = Slider::new(&mut zoom, 0..=100)
            .custom_formatter(|value, _| format!("{:.2}x", 1.0 + value / 100.0))
            .text("Zoom");
        if ui.add(slider).changed() {
            send(Command::Zoom(zoom));
        }
        ui.horizontal(|ui| {
            let fovs = Fov::ALL.map(|fov| (fov, fov.label()));
            if let Some(fov) = segmented(ui, state.fov, &fovs) {
                send(Command::Fov(fov));
            }
            if ui
                .button("Reset")
                .on_hover_text("Centre the gimbal and zoom out")
                .clicked()
            {
                link.send(CameraCommand::ResetView);
            }
        });
    }
}

fn tracking(send: &impl Fn(Command), state: &CameraState, ui: &mut Ui) {
    section(ui, "AI human tracking");
    let framing = match state.ai_mode {
        Some(AiMode::Human(framing)) => Some(framing),
        _ => None,
    };
    let mut tracking_on = framing.is_some();
    if ui.toggle_value(&mut tracking_on, "Tracking").changed() {
        send(Command::AiMode(if tracking_on {
            AiMode::Human(HumanFraming::Normal)
        } else {
            AiMode::Off
        }));
    }
    let framings = HumanFraming::ALL.map(|framing| (framing, framing.label()));
    if let Some(framing) = segmented(ui, framing, &framings) {
        send(Command::AiMode(AiMode::Human(framing)));
    }
    ui.horizontal(|ui| {
        let mut zone = state.zone_tracking.unwrap_or(false);
        if ui.checkbox(&mut zone, "Zone tracking").changed() {
            send(Command::ZoneTracking(zone));
        }
    });
    ui.horizontal(|ui| {
        ui.label("Speed");
        let speeds = TrackingSpeed::ALL.map(|speed| (speed, speed.label()));
        if let Some(speed) = segmented(ui, state.tracking_speed, &speeds) {
            send(Command::TrackingSpeed(speed));
        }
    });
}

fn scenes(send: &impl Fn(Command), state: &CameraState, ui: &mut Ui) {
    section(ui, "AI mode");
    let scenes = AiMode::SCENES.map(|mode| (mode, mode.label()));
    if let Some(mode) = segmented(ui, state.ai_mode, &scenes) {
        let toggled_off = state.ai_mode == Some(mode);
        send(Command::AiMode(if toggled_off {
            AiMode::Off
        } else {
            mode
        }));
    }
    if state.ai_switching {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.weak("Switching mode…");
        });
    }
}

fn presets(link: &CameraLink, state: &CameraState, ui: &mut Ui) {
    section(ui, "Presets");
    ui.horizontal_wrapped(|ui| {
        for (slot, preset) in state.presets.iter().enumerate().take(PRESET_SLOTS) {
            let recall = ui
                .add_enabled(
                    preset.is_some(),
                    Button::new(format!("Preset {}", slot + 1)),
                )
                .on_hover_text("Move to this saved position");
            if recall.clicked() {
                link.send(CameraCommand::RecallPreset(slot));
            }
            let save = ui
                .small_button("Save")
                .on_hover_text("Save the current gimbal position and zoom here");
            if save.clicked() {
                link.send(CameraCommand::SavePreset(slot));
            }
            ui.add_space(6.0);
        }
    });
}

fn stick_to_speed(deflection: Vec2) -> GimbalAngles {
    let curve = |value: f32| value * value.abs() * MAX_GIMBAL_SPEED;
    GimbalAngles {
        pitch: curve(deflection.y) * PITCH_SIGN,
        roll: 0.0,
        yaw: curve(deflection.x) * YAW_SIGN,
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_GIMBAL_SPEED, stick_to_speed};
    use crate::proto::GimbalAngles;
    use egui::vec2;

    #[test]
    fn centred_stick_means_no_motion() {
        assert_eq!(stick_to_speed(vec2(0.0, 0.0)), GimbalAngles::default());
    }

    #[test]
    fn full_deflection_reaches_max_speed_with_its_sign() {
        let speed = stick_to_speed(vec2(-1.0, 1.0));
        assert_eq!(speed.yaw, -MAX_GIMBAL_SPEED);
        assert_eq!(speed.pitch, MAX_GIMBAL_SPEED);
    }

    #[test]
    fn half_deflection_is_a_quarter_speed() {
        assert_eq!(stick_to_speed(vec2(0.5, 0.0)).yaw, MAX_GIMBAL_SPEED / 4.0);
    }
}
