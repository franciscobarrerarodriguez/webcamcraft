use super::ai_mode::AiMode;
use super::fov::Fov;
use super::proto_error::ProtoError;
use super::run_state::RunState;

const ZOOM: usize = 4;
const HDR: usize = 6;
const RUN_STATE: usize = 9;
const FOV: usize = 17;
const AI_WORK_MODE: usize = 24;
const AI_SUB_MODE: usize = 28;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CameraStatus {
    pub(crate) ai_mode: Option<AiMode>,
    pub(crate) fov: Option<Fov>,
    pub(crate) hdr: Option<bool>,
    pub(crate) run_state: Option<RunState>,
    pub(crate) zoom: u8,
}

impl CameraStatus {
    pub(crate) fn parse(raw: &[u8]) -> Result<Self, ProtoError> {
        if raw.len() <= AI_SUB_MODE {
            return Err(ProtoError::Truncated);
        }
        Ok(Self {
            ai_mode: AiMode::from_wire(raw[AI_WORK_MODE], raw[AI_SUB_MODE]),
            fov: Fov::from_wire(raw[FOV]),
            hdr: match raw[HDR] {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            },
            run_state: RunState::from_wire(raw[RUN_STATE]),
            zoom: raw[ZOOM],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::CameraStatus;
    use crate::proto::ai_mode::AiMode;
    use crate::proto::fov::Fov;
    use crate::proto::human_framing::HumanFraming;
    use crate::proto::run_state::RunState;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|index| {
                u8::from_str_radix(&text[index..index + 2], 16).expect("test vectors are valid hex")
            })
            .collect()
    }

    #[test]
    fn parses_an_idle_sleeping_camera() {
        let raw = hex("2101010200000101010378000001011500000000017f2100000143000000001e00030000");
        let status = CameraStatus::parse(&raw).expect("captured block is complete");
        assert_eq!(status.ai_mode, Some(AiMode::Off));
        assert_eq!(status.fov, Some(Fov::Wide));
        assert_eq!(status.hdr, Some(true));
        assert_eq!(status.run_state, Some(RunState::Asleep));
        assert_eq!(status.zoom, 0);
    }

    #[test]
    fn parses_hdr_turned_off() {
        let raw = hex("2101010200000001010378000001011500000000017f2100020143000100001e00030000");
        assert_eq!(
            CameraStatus::parse(&raw).map(|status| status.hdr),
            Ok(Some(false))
        );
    }

    #[test]
    fn parses_human_tracking_with_its_framing() {
        let raw = hex("2101010200000101010378000001011500000000017f2100020143000200001e00030000");
        let status = CameraStatus::parse(&raw).expect("captured block is complete");
        assert_eq!(status.ai_mode, Some(AiMode::Human(HumanFraming::CloseUp)));
    }

    #[test]
    fn parses_scene_modes() {
        let whiteboard =
            hex("2101000200000101010178000001011500000000017f2100040143000000001e00030000");
        let desk = hex("2101000200000101010178000001011500000000017f2100050143000000001e00030000");
        assert_eq!(
            CameraStatus::parse(&whiteboard).map(|status| status.ai_mode),
            Ok(Some(AiMode::Whiteboard))
        );
        assert_eq!(
            CameraStatus::parse(&desk).map(|status| status.ai_mode),
            Ok(Some(AiMode::Desk))
        );
    }

    #[test]
    fn reports_switching_as_unknown_mode() {
        let raw = hex("2101010200000101010378000001011500000000017f2100060143000400001e00030000");
        assert_eq!(
            CameraStatus::parse(&raw).map(|status| status.ai_mode),
            Ok(None)
        );
    }

    #[test]
    fn parses_an_awake_camera_with_custom_zoom() {
        let raw = hex("2101000232000101010178000001011500030000017f2100000143000000001e00030000");
        let status = CameraStatus::parse(&raw).expect("captured block is complete");
        assert_eq!(status.run_state, Some(RunState::Awake));
        assert_eq!(status.fov, None);
        assert_eq!(status.zoom, 50);
    }

    #[test]
    fn parses_medium_fov() {
        let raw = hex("2101000205000101010178000001011500010000017f2100000143000000001e00030000");
        assert_eq!(
            CameraStatus::parse(&raw).map(|status| status.fov),
            Ok(Some(Fov::Medium))
        );
    }

    #[test]
    fn rejects_a_truncated_block() {
        assert!(CameraStatus::parse(&[0x21; 20]).is_err());
    }
}
