use crate::proto::{Command, ImageControl};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CameraCommand {
    LoadImageSettings,
    RecallPreset(usize),
    ResetImageSettings,
    ResetView,
    SavePreset(usize),
    Send(Command),
    SetImageControl(ImageControl, i32),
}

impl CameraCommand {
    fn coalesce_key(self) -> Option<CoalesceKey> {
        match self {
            Self::Send(Command::GimbalSpeed(_) | Command::GimbalStop) => Some(CoalesceKey::Motion),
            Self::Send(Command::Zoom(_)) => Some(CoalesceKey::Zoom),
            Self::SetImageControl(control, _) => Some(CoalesceKey::Image(control)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CoalesceKey {
    Image(ImageControl),
    Motion,
    Zoom,
}

pub(crate) fn coalesce(batch: Vec<CameraCommand>) -> Vec<CameraCommand> {
    let mut kept: Vec<CameraCommand> = Vec::with_capacity(batch.len());
    for command in batch {
        if let Some(key) = command.coalesce_key() {
            kept.retain(|earlier| earlier.coalesce_key() != Some(key));
        }
        kept.push(command);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::{CameraCommand, coalesce};
    use crate::proto::{Command, Fov, GimbalAngles, ImageControl};

    fn speed(yaw: f32) -> CameraCommand {
        CameraCommand::Send(Command::GimbalSpeed(GimbalAngles {
            pitch: 0.0,
            roll: 0.0,
            yaw,
        }))
    }

    #[test]
    fn keeps_only_the_latest_joystick_command() {
        let batch = vec![
            speed(1.0),
            speed(2.0),
            CameraCommand::Send(Command::GimbalStop),
        ];
        assert_eq!(
            coalesce(batch),
            vec![CameraCommand::Send(Command::GimbalStop)]
        );
    }

    #[test]
    fn keeps_discrete_commands_in_order_around_coalesced_ones() {
        let fov = CameraCommand::Send(Command::Fov(Fov::Narrow));
        let batch = vec![
            CameraCommand::Send(Command::Zoom(10)),
            fov,
            CameraCommand::Send(Command::Zoom(40)),
            CameraCommand::SavePreset(0),
        ];
        assert_eq!(
            coalesce(batch),
            vec![
                fov,
                CameraCommand::Send(Command::Zoom(40)),
                CameraCommand::SavePreset(0)
            ]
        );
    }

    #[test]
    fn coalesces_image_sliders_per_control() {
        let batch = vec![
            CameraCommand::SetImageControl(ImageControl::Brightness, 1),
            CameraCommand::SetImageControl(ImageControl::Contrast, 5),
            CameraCommand::SetImageControl(ImageControl::Brightness, 9),
        ];
        assert_eq!(
            coalesce(batch),
            vec![
                CameraCommand::SetImageControl(ImageControl::Contrast, 5),
                CameraCommand::SetImageControl(ImageControl::Brightness, 9),
            ]
        );
    }
}
