use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::camera_command::{CameraCommand, coalesce};
use super::camera_error::CameraError;
use super::camera_state::CameraState;
use super::connection::Connection;
use super::image_settings::ImageSettings;
use super::preset::Preset;
use super::preset_store::PresetStore;
use super::session::Session;
use crate::proto::wire::OBSBOT_VENDOR_ID;
use crate::proto::{CameraStatus, Command, ControlStyle, GimbalAngles, ImageControl, RunState};
use crate::usb::UvcInterface;

const SCAN_INTERVAL: Duration = Duration::from_secs(1);
const STATUS_INTERVAL: Duration = Duration::from_secs(1);
const STATUS_AFTER_CHANGE: Duration = Duration::from_millis(250);
const MOTION_WATCHDOG: Duration = Duration::from_millis(600);
const STATUS_FAILURES_BEFORE_RECONNECT: u32 = 3;
const WAKE_SETTLE: Duration = Duration::from_secs(4);

pub(super) struct Worker {
    pub(super) commands: Receiver<CameraCommand>,
    pub(super) presets: PresetStore,
    pub(super) repaint: Box<dyn Fn() + Send>,
    pub(super) shared: Arc<Mutex<CameraState>>,
}

enum SessionEnd {
    Lost,
    Shutdown,
}

impl Worker {
    fn apply_status(&self, status: CameraStatus) -> bool {
        let mut woke = false;
        self.update(|state| {
            woke = state.run_state != Some(RunState::Awake)
                && status.run_state == Some(RunState::Awake);
            state.ai_switching = status.ai_mode.is_none();
            if status.ai_mode.is_some() {
                state.ai_mode = status.ai_mode;
            }
            state.fov = status.fov;
            state.hdr = status.hdr;
            state.run_state = status.run_state;
            state.zoom = u16::from(status.zoom);
        });
        woke
    }

    fn attend(&mut self, mut session: Session) -> SessionEnd {
        if let Err(error) = session.greet() {
            log::debug!("greeting unanswered: {error}");
        }
        let model = session.model();
        log::info!("connected to {model}");
        self.update(|state| state.connection = Connection::Connected { model });
        match session.firmware_version() {
            Ok(firmware) => self.update(|state| state.firmware = Some(firmware)),
            Err(error) => log::debug!("firmware version unanswered: {error}"),
        }

        let mut failures = 0;
        let mut moving_since: Option<Instant> = None;
        let mut next_status = Instant::now();
        let mut picture_due: Option<Instant> = None;
        loop {
            if Instant::now() >= next_status {
                match session.status() {
                    Ok(status) => {
                        failures = 0;
                        if self.apply_status(status) {
                            picture_due = Some(Instant::now() + WAKE_SETTLE);
                        }
                        if picture_due.is_some_and(|due| Instant::now() >= due) {
                            picture_due = None;
                            if self.read(|state| state.image != ImageSettings::NotLoaded) {
                                self.read_camera_picture(&mut session);
                            }
                        }
                    }
                    Err(error) if error.is_disconnect() => return SessionEnd::Lost,
                    Err(error) => {
                        failures += 1;
                        log::debug!("status read failed: {error}");
                        if failures >= STATUS_FAILURES_BEFORE_RECONNECT {
                            return SessionEnd::Lost;
                        }
                    }
                }
                next_status = Instant::now() + STATUS_INTERVAL;
            }
            if let Some(since) = moving_since
                && since.elapsed() >= MOTION_WATCHDOG
            {
                log::debug!("joystick went quiet; stopping the gimbal");
                moving_since = None;
                if let Err(error) = session.execute(Command::GimbalStop) {
                    self.report(&error);
                }
            }

            let wait = next_status.saturating_duration_since(Instant::now());
            let first = match self.commands.recv_timeout(wait.min(MOTION_WATCHDOG)) {
                Ok(command) => command,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    if moving_since.is_some() {
                        let _ = session.execute(Command::GimbalStop);
                    }
                    return SessionEnd::Shutdown;
                }
            };
            let batch: Vec<CameraCommand> = std::iter::once(first)
                .chain(self.commands.try_iter())
                .collect();
            for command in coalesce(batch) {
                match command {
                    CameraCommand::Send(Command::GimbalSpeed(_)) => {
                        moving_since = Some(Instant::now());
                    }
                    CameraCommand::Send(Command::GimbalStop) => moving_since = None,
                    _ => {}
                }
                match self.handle(command, &mut session) {
                    Ok(changes_status) => {
                        if changes_status {
                            next_status = next_status.min(Instant::now() + STATUS_AFTER_CHANGE);
                        }
                    }
                    Err(error) if error.is_disconnect() => return SessionEnd::Lost,
                    Err(error) => self.report(&error),
                }
            }
        }
    }

    fn handle(
        &mut self,
        command: CameraCommand,
        session: &mut Session,
    ) -> Result<bool, CameraError> {
        match command {
            CameraCommand::LoadImageSettings => {
                self.update(|state| state.image = ImageSettings::Loading);
                let settings = load_image_settings(session);
                self.update(|state| state.image = settings);
                self.read_camera_picture(session);
                Ok(false)
            }
            CameraCommand::RecallPreset(slot) => {
                let Some(preset) = self.presets.get(slot) else {
                    return Ok(false);
                };
                session.execute(Command::GimbalAngle(preset.angles))?;
                self.send(Command::Zoom(preset.zoom), session)
            }
            CameraCommand::ResetImageSettings => {
                reset_image_settings(session)?;
                let settings = load_image_settings(session);
                self.update(|state| state.image = settings);
                Ok(false)
            }
            CameraCommand::ResetView => {
                session.execute(Command::GimbalAngle(GimbalAngles::default()))?;
                self.send(Command::Zoom(0), session)
            }
            CameraCommand::SavePreset(slot) => {
                let angles = session.gimbal_angles()?;
                let zoom = self.read(|state| state.zoom);
                if let Err(error) = self.presets.set(Preset { angles, zoom }, slot) {
                    log::warn!("could not save presets: {error}");
                }
                let presets = self.presets.slots();
                self.update(|state| state.presets = presets);
                Ok(false)
            }
            CameraCommand::Send(command) => self.send(command, session),
            CameraCommand::SetImageControl(control, value) => {
                session.write_image_control(control, value)?;
                self.refresh_image_controls(control, session);
                Ok(false)
            }
        }
    }

    fn read<T>(&self, reader: impl FnOnce(&CameraState) -> T) -> T {
        reader(&self.shared.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn read_camera_picture(&self, session: &mut Session) {
        let face_exposure = session
            .face_exposure()
            .inspect_err(|error| log::debug!("face exposure read failed: {error}"))
            .ok();
        let mirror = session
            .mirror()
            .inspect_err(|error| log::debug!("mirror read failed: {error}"))
            .ok();
        self.update(|state| {
            state.face_exposure = face_exposure.or(state.face_exposure);
            state.mirror = mirror.or(state.mirror);
        });
    }

    fn refresh_image_controls(&self, control: ImageControl, session: &Session) {
        let ImageSettings::Loaded(mut controls) = self.read(|state| state.image.clone()) else {
            return;
        };
        for entry in &mut controls {
            if entry.control == control || entry.control.auto_partner() == Some(control) {
                match session.read_image_control(entry.control) {
                    Ok(fresh) => *entry = fresh,
                    Err(error) => log::debug!("re-read of {:?} failed: {error}", entry.control),
                }
            }
        }
        self.update(|state| state.image = ImageSettings::Loaded(controls));
    }

    fn report(&self, error: &CameraError) {
        log::warn!("{error}");
        let message = error.to_string();
        self.update(|state| state.last_error = Some(message));
    }

    pub(super) fn run(mut self) {
        let presets = self.presets.slots();
        self.update(|state| state.presets = presets);
        loop {
            match UvcInterface::open_first(OBSBOT_VENDOR_ID) {
                Ok(Some(interface)) => {
                    let ended = self.attend(Session::new(interface));
                    self.update(|state| *state = state.disconnected(Connection::Searching));
                    if matches!(ended, SessionEnd::Shutdown) {
                        return;
                    }
                    continue;
                }
                Ok(None) => self.update(|state| {
                    if state.connection != Connection::Searching {
                        *state = state.disconnected(Connection::Searching);
                    }
                }),
                Err(error) => {
                    log::warn!("scan failed: {error}");
                    self.update(|state| {
                        *state = state.disconnected(Connection::Failed(error.to_string()));
                    });
                }
            }
            if matches!(
                self.commands.recv_timeout(SCAN_INTERVAL),
                Err(RecvTimeoutError::Disconnected)
            ) {
                return;
            }
        }
    }

    fn send(&self, command: Command, session: &mut Session) -> Result<bool, CameraError> {
        session.execute(command)?;
        self.update(|state| {
            state.last_error = None;
            match command {
                Command::AiMode(mode) => state.ai_mode = Some(mode),
                Command::FaceExposure(enabled) => state.face_exposure = Some(enabled),
                Command::Fov(fov) => state.fov = Some(fov),
                Command::Hdr(enabled) => state.hdr = Some(enabled),
                Command::Mirror(enabled) => state.mirror = Some(enabled),
                Command::RunState(run_state) => state.run_state = Some(run_state),
                Command::TrackingSpeed(speed) => state.tracking_speed = Some(speed),
                Command::ZoneTracking(enabled) => state.zone_tracking = Some(enabled),
                Command::Zoom(zoom) => state.zoom = zoom,
                Command::GimbalAngle(_) | Command::GimbalSpeed(_) | Command::GimbalStop => {}
            }
        });
        Ok(matches!(
            command,
            Command::AiMode(_)
                | Command::Fov(_)
                | Command::Hdr(_)
                | Command::RunState(_)
                | Command::Zoom(_)
        ))
    }

    fn update(&self, mutate: impl FnOnce(&mut CameraState)) {
        mutate(&mut self.shared.lock().unwrap_or_else(PoisonError::into_inner));
        (self.repaint)();
    }
}

fn load_image_settings(session: &Session) -> ImageSettings {
    let supported = session.supported_image_controls();
    if supported.is_empty() {
        return ImageSettings::Unavailable(
            "This camera did not describe any picture controls.".into(),
        );
    }
    let controls: Vec<_> = supported
        .into_iter()
        .filter_map(|control| match session.read_image_control(control) {
            Ok(state) => Some(state),
            Err(error) => {
                log::debug!("skipping {control:?}: {error}");
                None
            }
        })
        .collect();
    if controls.is_empty() {
        ImageSettings::Unavailable("The camera rejected every picture-control read.".into())
    } else {
        ImageSettings::Loaded(controls)
    }
}

fn reset_image_settings(session: &Session) -> Result<(), CameraError> {
    let (switches, values): (Vec<_>, Vec<_>) = session
        .supported_image_controls()
        .into_iter()
        .partition(|control| control.style() == ControlStyle::Toggle);
    for control in switches.into_iter().chain(values) {
        let state = session.read_image_control(control)?;
        let gated_by_auto = control.auto_partner().is_some_and(|auto| {
            session
                .read_image_control(auto)
                .is_ok_and(|auto_state| auto.is_on(auto_state.value))
        });
        if !gated_by_auto {
            session.write_image_control(control, state.default)?;
        }
    }
    Ok(())
}
