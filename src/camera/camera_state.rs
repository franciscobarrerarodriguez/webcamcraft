use super::connection::Connection;
use super::image_settings::ImageSettings;
use super::preset::Preset;
use crate::proto::{AiMode, CameraStatus, Command, FirmwareVersion, Fov, RunState, TrackingSpeed};

pub(crate) const PRESET_SLOTS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CameraState {
    pub(crate) ai_mode: Option<AiMode>,
    pub(crate) ai_switching: bool,
    pub(crate) connection: Connection,
    pub(crate) face_exposure: Option<bool>,
    pub(crate) firmware: Option<FirmwareVersion>,
    pub(crate) fov: Option<Fov>,
    pub(crate) hdr: Option<bool>,
    pub(crate) image: ImageSettings,
    pub(crate) last_error: Option<String>,
    pub(crate) mirror: Option<bool>,
    pub(crate) presets: [Option<Preset>; PRESET_SLOTS],
    pub(crate) run_state: Option<RunState>,
    pub(crate) tracking_speed: Option<TrackingSpeed>,
    pub(crate) zone_tracking: Option<bool>,
    pub(crate) zoom: u16,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            ai_mode: None,
            ai_switching: false,
            connection: Connection::Searching,
            face_exposure: None,
            firmware: None,
            fov: None,
            hdr: None,
            image: ImageSettings::NotLoaded,
            last_error: None,
            mirror: None,
            presets: [None; PRESET_SLOTS],
            run_state: None,
            tracking_speed: None,
            zone_tracking: None,
            zoom: 0,
        }
    }
}

impl CameraState {
    pub(crate) fn apply_command(&mut self, command: Command) {
        self.last_error = None;
        match command {
            Command::AiMode(mode) => self.ai_mode = Some(mode),
            Command::FaceExposure(enabled) => self.face_exposure = Some(enabled),
            Command::Fov(fov) => self.fov = Some(fov),
            Command::Hdr(enabled) => self.hdr = Some(enabled),
            Command::Mirror(enabled) => self.mirror = Some(enabled),
            Command::RunState(run_state) => self.run_state = Some(run_state),
            Command::TrackingSpeed(speed) => self.tracking_speed = Some(speed),
            Command::ZoneTracking(enabled) => self.zone_tracking = Some(enabled),
            Command::Zoom(zoom) => self.zoom = zoom,
            Command::GimbalAngle(_) | Command::GimbalSpeed(_) | Command::GimbalStop => {}
        }
    }

    pub(crate) fn apply_status(&mut self, status: CameraStatus) -> bool {
        let woke =
            self.run_state != Some(RunState::Awake) && status.run_state == Some(RunState::Awake);
        self.ai_switching = status.ai_mode.is_none();
        if status.ai_mode.is_some() {
            self.ai_mode = status.ai_mode;
        }
        self.fov = status.fov;
        self.hdr = status.hdr;
        self.run_state = status.run_state;
        self.zoom = u16::from(status.zoom);
        woke
    }

    pub(crate) fn disconnected(&self, connection: Connection) -> Self {
        Self {
            connection,
            presets: self.presets,
            ..Self::default()
        }
    }

    pub(crate) fn is_connected(&self) -> bool {
        matches!(self.connection, Connection::Connected { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::CameraState;
    use crate::proto::{CameraStatus, Command, RunState, TrackingSpeed};
    use crate::test_support::{AWAKE_STATUS, SLEEPING_STATUS, hex};

    fn status(text: &str) -> CameraStatus {
        CameraStatus::parse(&hex(text)).expect("captured block is complete")
    }

    #[test]
    fn reports_a_wake_only_on_the_change_to_awake() {
        let mut state = CameraState::default();
        assert!(!state.apply_status(status(SLEEPING_STATUS)));
        assert!(state.apply_status(status(AWAKE_STATUS)));
        assert!(!state.apply_status(status(AWAKE_STATUS)));
        assert_eq!(state.run_state, Some(RunState::Awake));
    }

    #[test]
    fn remembers_settings_the_camera_never_reports() {
        let mut state = CameraState {
            last_error: Some("old".into()),
            ..CameraState::default()
        };
        state.apply_command(Command::TrackingSpeed(TrackingSpeed::Sport));
        state.apply_command(Command::ZoneTracking(true));
        assert_eq!(state.tracking_speed, Some(TrackingSpeed::Sport));
        assert_eq!(state.zone_tracking, Some(true));
        assert_eq!(state.last_error, None);
    }
}
