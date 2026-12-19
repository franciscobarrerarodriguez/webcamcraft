use super::connection::Connection;
use super::image_settings::ImageSettings;
use super::preset::Preset;
use crate::proto::{AiMode, FirmwareVersion, Fov, RunState, TrackingSpeed};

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
