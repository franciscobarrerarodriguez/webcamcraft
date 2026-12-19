use super::ai_mode::AiMode;
use super::control_write::ControlWrite;
use super::fov::Fov;
use super::frame_kind::FrameKind;
use super::gimbal_angles::GimbalAngles;
use super::proto_error::ProtoError;
use super::remo_frame::RemoFrame;
use super::run_state::RunState;
use super::tracking_speed::TrackingSpeed;
use super::unit_kind::UnitKind;
use super::wire::{
    CT_ZOOM_ABSOLUTE, DIRECT_SET_AI_MODE, DIRECT_SET_FACE_EXPOSURE, DIRECT_SET_FOV, DIRECT_SET_HDR,
    EXTENSION_UNIT_PAYLOAD_LENGTH, EXTENSION_UNIT_SELECTOR_DIRECT, EXTENSION_UNIT_SELECTOR_REMO,
    REMO_ADDRESS_AI, REMO_ADDRESS_CAMERA, REMO_ADDRESS_HOST, REMO_GIMBAL_ANGLE, REMO_GIMBAL_SPEED,
    REMO_GIMBAL_STOP, REMO_MIRROR, REMO_RUN_STATUS, REMO_TRACK_SPEED, REMO_ZONE_TRACKING, ZOOM_MAX,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    AiMode(AiMode),
    FaceExposure(bool),
    Fov(Fov),
    GimbalAngle(GimbalAngles),
    GimbalSpeed(GimbalAngles),
    GimbalStop,
    Hdr(bool),
    Mirror(bool),
    RunState(RunState),
    TrackingSpeed(TrackingSpeed),
    ZoneTracking(bool),
    Zoom(u16),
}

impl Command {
    pub(crate) fn changes_status(self) -> bool {
        matches!(
            self,
            Self::AiMode(_) | Self::Fov(_) | Self::Hdr(_) | Self::RunState(_) | Self::Zoom(_)
        )
    }

    pub(crate) fn to_write(self, sequence: u16) -> Result<ControlWrite, ProtoError> {
        let remo = |command: u16, destination: u8, payload: Vec<u8>| {
            remo_write(&RemoFrame {
                command,
                destination,
                kind: FrameKind::Write,
                payload,
                sequence,
                source: REMO_ADDRESS_HOST,
            })
        };
        match self {
            Self::AiMode(mode) => {
                let (work, sub) = mode.wire();
                Ok(direct(&[DIRECT_SET_AI_MODE, 2, work, sub]))
            }
            Self::FaceExposure(enabled) => {
                Ok(direct(&[DIRECT_SET_FACE_EXPOSURE, 1, u8::from(enabled)]))
            }
            Self::Fov(fov) => Ok(direct(&[DIRECT_SET_FOV, 1, fov.wire()])),
            Self::GimbalAngle(angles) => {
                remo(REMO_GIMBAL_ANGLE, REMO_ADDRESS_AI, angles.to_payload())
            }
            Self::GimbalSpeed(speed) => {
                remo(REMO_GIMBAL_SPEED, REMO_ADDRESS_AI, speed.to_payload())
            }
            Self::GimbalStop => remo(REMO_GIMBAL_STOP, REMO_ADDRESS_AI, Vec::new()),
            Self::Hdr(enabled) => Ok(direct(&[DIRECT_SET_HDR, 1, u8::from(enabled)])),
            Self::Mirror(enabled) => remo(
                REMO_MIRROR,
                REMO_ADDRESS_CAMERA,
                u32::from(enabled).to_le_bytes().to_vec(),
            ),
            Self::RunState(state) => remo(
                REMO_RUN_STATUS,
                REMO_ADDRESS_CAMERA,
                state.request_payload(),
            ),
            Self::TrackingSpeed(speed) => {
                remo(REMO_TRACK_SPEED, REMO_ADDRESS_AI, vec![speed.wire()])
            }
            Self::ZoneTracking(enabled) => {
                remo(REMO_ZONE_TRACKING, REMO_ADDRESS_AI, vec![u8::from(enabled)])
            }
            Self::Zoom(value) => Ok(ControlWrite {
                data: value.min(ZOOM_MAX).to_le_bytes().to_vec(),
                selector: CT_ZOOM_ABSOLUTE,
                unit: UnitKind::CameraTerminal,
            }),
        }
    }
}

pub(crate) fn remo_query(
    command: u16,
    destination: u8,
    sequence: u16,
) -> Result<[u8; EXTENSION_UNIT_PAYLOAD_LENGTH], ProtoError> {
    RemoFrame {
        command,
        destination,
        kind: FrameKind::Query,
        payload: Vec::new(),
        sequence,
        source: REMO_ADDRESS_HOST,
    }
    .encode()
}

fn direct(command: &[u8]) -> ControlWrite {
    let mut data = vec![0u8; EXTENSION_UNIT_PAYLOAD_LENGTH];
    data[..command.len()].copy_from_slice(command);
    ControlWrite {
        data,
        selector: EXTENSION_UNIT_SELECTOR_DIRECT,
        unit: UnitKind::Extension,
    }
}

fn remo_write(frame: &RemoFrame) -> Result<ControlWrite, ProtoError> {
    Ok(ControlWrite {
        data: frame.encode()?.to_vec(),
        selector: EXTENSION_UNIT_SELECTOR_REMO,
        unit: UnitKind::Extension,
    })
}

#[cfg(test)]
mod tests {
    use super::Command;
    use crate::proto::ai_mode::AiMode;
    use crate::proto::fov::Fov;
    use crate::proto::human_framing::HumanFraming;
    use crate::proto::run_state::RunState;
    use crate::proto::tracking_speed::TrackingSpeed;
    use crate::proto::unit_kind::UnitKind;
    use crate::proto::wire::{
        CT_ZOOM_ABSOLUTE, EXTENSION_UNIT_SELECTOR_DIRECT, EXTENSION_UNIT_SELECTOR_REMO,
    };

    fn write(command: Command, sequence: u16) -> crate::proto::control_write::ControlWrite {
        command.to_write(sequence).expect("command encodes")
    }

    #[test]
    fn sends_ai_modes_as_direct_commands_like_the_sdk() {
        let upper = write(Command::AiMode(AiMode::Human(HumanFraming::UpperBody)), 0);
        assert_eq!(upper.selector, EXTENSION_UNIT_SELECTOR_DIRECT);
        assert_eq!(upper.unit, UnitKind::Extension);
        assert_eq!(&upper.data[..4], &[0x16, 0x02, 0x02, 0x01]);
        assert_eq!(upper.data.len(), 60);
        assert!(upper.data[4..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn sends_fov_as_a_captured_direct_command() {
        let medium = write(Command::Fov(Fov::Medium), 0);
        assert_eq!(&medium.data[..4], &[0x04, 0x01, 0x01, 0x00]);
    }

    #[test]
    fn sends_hdr_and_face_exposure_as_captured_direct_commands() {
        let hdr_on = write(Command::Hdr(true), 0);
        assert_eq!(hdr_on.selector, EXTENSION_UNIT_SELECTOR_DIRECT);
        assert_eq!(&hdr_on.data[..4], &[0x01, 0x01, 0x01, 0x00]);
        let face_off = write(Command::FaceExposure(false), 0);
        assert_eq!(&face_off.data[..4], &[0x03, 0x01, 0x00, 0x00]);
    }

    #[test]
    fn sends_mirror_byte_for_byte_like_the_sdk() {
        let mirror = write(Command::Mirror(true), 9);
        assert_eq!(mirror.selector, EXTENSION_UNIT_SELECTOR_REMO);
        assert_eq!(
            &mirror.data[..20],
            &[
                0xAA, 0x25, 0x09, 0x00, 0x0C, 0x00, 0xF8, 0xE0, 0x0A, 0x02, 0x42, 0x18, 0x04, 0x00,
                0xBF, 0xFB, 0x01, 0x00, 0x00, 0x00
            ]
        );
        let off = write(Command::Mirror(false), 15);
        assert_eq!(
            &off.data[..20],
            &[
                0xAA, 0x25, 0x0F, 0x00, 0x0C, 0x00, 0x18, 0xFF, 0x0A, 0x02, 0x42, 0x18, 0x04, 0x00,
                0xBE, 0x07, 0x00, 0x00, 0x00, 0x00
            ]
        );
    }

    #[test]
    fn sends_tracking_speed_as_a_remo_write_on_selector_two() {
        let sport = write(Command::TrackingSpeed(TrackingSpeed::Sport), 3);
        assert_eq!(sport.selector, EXTENSION_UNIT_SELECTOR_REMO);
        assert_eq!(&sport.data[..2], &[0xAA, 0x25]);
        assert_eq!(&sport.data[2..4], &[3, 0]);
        assert_eq!(sport.data[16], 3);
    }

    #[test]
    fn sends_wake_and_sleep_byte_for_byte_like_the_sdk() {
        let wake = write(Command::RunState(RunState::Awake), 5);
        assert_eq!(wake.selector, EXTENSION_UNIT_SELECTOR_REMO);
        assert_eq!(
            &wake.data[..20],
            &[
                0xAA, 0x25, 0x05, 0x00, 0x0C, 0x00, 0x59, 0x6D, 0x0A, 0x02, 0xC2, 0xA0, 0x04, 0x00,
                0xBE, 0x07, 0x00, 0x00, 0x00, 0x00
            ]
        );
        let sleep = write(Command::RunState(RunState::Asleep), 6);
        assert_eq!(
            &sleep.data[..20],
            &[
                0xAA, 0x25, 0x06, 0x00, 0x0C, 0x00, 0xA9, 0x62, 0x0A, 0x02, 0xC2, 0xA0, 0x04, 0x00,
                0xBF, 0xFB, 0x01, 0x00, 0x00, 0x00
            ]
        );
    }

    #[test]
    fn sends_zoom_to_the_camera_terminal_clamped_to_two_x() {
        let zoom = write(Command::Zoom(150), 0);
        assert_eq!(zoom.unit, UnitKind::CameraTerminal);
        assert_eq!(zoom.selector, CT_ZOOM_ABSOLUTE);
        assert_eq!(zoom.data, vec![100, 0]);
    }
}
