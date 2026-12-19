use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use super::camera_command::{CameraCommand, coalesce};
use super::camera_error::CameraError;
use super::connection::Connection;
use super::image_settings::ImageSettings;
use super::picture_controls;
use super::preset::Preset;
use super::preset_store::PresetStore;
use super::session::Session;
use super::shared_state::SharedState;
use crate::proto::{Command, GimbalAngles};
use crate::usb::Connector;

const MOTION_WATCHDOG: Duration = Duration::from_millis(600);
const SCAN_INTERVAL: Duration = Duration::from_secs(1);
const STATUS_AFTER_CHANGE: Duration = Duration::from_millis(250);
const STATUS_FAILURES_BEFORE_RECONNECT: u32 = 3;
const STATUS_INTERVAL: Duration = Duration::from_secs(1);
const WAKE_SETTLE: Duration = Duration::from_secs(4);

type CameraSession<C> = Session<<C as Connector>::Transport>;

pub(super) struct Worker<C> {
    pub(super) commands: Receiver<CameraCommand>,
    pub(super) connector: C,
    pub(super) presets: PresetStore,
    pub(super) shared: SharedState,
}

#[derive(Debug, Eq, PartialEq)]
enum SessionEnd {
    Lost,
    Shutdown,
}

impl<C: Connector> Worker<C> {
    fn attend(&mut self, mut session: CameraSession<C>) -> SessionEnd {
        if let Err(error) = session.greet() {
            log::debug!("greeting unanswered: {error}");
        }
        let model = session.model();
        log::info!("connected to {model}");
        self.shared
            .update(|state| state.connection = Connection::Connected { model });
        match session.firmware_version() {
            Ok(firmware) => self.shared.update(|state| state.firmware = Some(firmware)),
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
                        if self.shared.update(|state| state.apply_status(status)) {
                            picture_due = Some(Instant::now() + WAKE_SETTLE);
                        }
                        if picture_due.is_some_and(|due| Instant::now() >= due) {
                            picture_due = None;
                            if self
                                .shared
                                .read(|state| state.image != ImageSettings::NotLoaded)
                            {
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
        session: &mut CameraSession<C>,
    ) -> Result<bool, CameraError> {
        match command {
            CameraCommand::LoadImageSettings => {
                self.shared
                    .update(|state| state.image = ImageSettings::Loading);
                let settings = picture_controls::load(session.bus());
                self.shared.update(|state| state.image = settings);
                self.read_camera_picture(session);
                Ok(false)
            }
            CameraCommand::RecallPreset(slot) => {
                self.presets.reload();
                let Some(preset) = self.presets.get(slot) else {
                    return Ok(false);
                };
                session.execute(Command::GimbalAngle(preset.angles))?;
                self.send(Command::Zoom(preset.zoom), session)
            }
            CameraCommand::ResetImageSettings => {
                picture_controls::reset(session.bus())?;
                let settings = picture_controls::load(session.bus());
                self.shared.update(|state| state.image = settings);
                Ok(false)
            }
            CameraCommand::ResetView => {
                session.execute(Command::GimbalAngle(GimbalAngles::default()))?;
                self.send(Command::Zoom(0), session)
            }
            CameraCommand::SavePreset(slot) => {
                let angles = session.gimbal_angles()?;
                let zoom = self.shared.read(|state| state.zoom);
                if let Err(error) = self.presets.set(Preset { angles, zoom }, slot) {
                    log::warn!("could not save presets: {error}");
                }
                let presets = self.presets.slots();
                self.shared.update(|state| state.presets = presets);
                Ok(false)
            }
            CameraCommand::Send(command) => self.send(command, session),
            CameraCommand::SetImageControl(control, value) => {
                picture_controls::write(session.bus(), control, value)?;
                let ImageSettings::Loaded(mut controls) =
                    self.shared.read(|state| state.image.clone())
                else {
                    return Ok(false);
                };
                picture_controls::refresh(session.bus(), control, &mut controls);
                self.shared
                    .update(|state| state.image = ImageSettings::Loaded(controls));
                Ok(false)
            }
        }
    }

    fn read_camera_picture(&self, session: &mut CameraSession<C>) {
        let face_exposure = session
            .face_exposure()
            .inspect_err(|error| log::debug!("face exposure read failed: {error}"))
            .ok();
        let mirror = session
            .mirror()
            .inspect_err(|error| log::debug!("mirror read failed: {error}"))
            .ok();
        self.shared.update(|state| {
            state.face_exposure = face_exposure.or(state.face_exposure);
            state.mirror = mirror.or(state.mirror);
        });
    }

    fn report(&self, error: &CameraError) {
        log::warn!("{error}");
        let message = error.to_string();
        self.shared.update(|state| state.last_error = Some(message));
    }

    pub(super) fn run(mut self) {
        let presets = self.presets.slots();
        self.shared.update(|state| state.presets = presets);
        loop {
            match self.connector.open() {
                Ok(Some(transport)) => {
                    let ended = self.attend(Session::new(transport));
                    self.shared
                        .update(|state| *state = state.disconnected(Connection::Searching));
                    if ended == SessionEnd::Shutdown {
                        return;
                    }
                    continue;
                }
                Ok(None) => self.shared.update(|state| {
                    if state.connection != Connection::Searching {
                        *state = state.disconnected(Connection::Searching);
                    }
                }),
                Err(error) => {
                    log::warn!("scan failed: {error}");
                    self.shared.update(|state| {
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

    fn send(&self, command: Command, session: &mut CameraSession<C>) -> Result<bool, CameraError> {
        session.execute(command)?;
        self.shared.update(|state| state.apply_command(command));
        Ok(command.changes_status())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};

    use super::{SessionEnd, Worker};
    use crate::camera::camera_command::CameraCommand;
    use crate::camera::camera_state::CameraState;
    use crate::camera::connection::Connection;
    use crate::camera::preset_store::PresetStore;
    use crate::camera::session::Session;
    use crate::camera::shared_state::SharedState;
    use crate::proto::wire::{REMO_DEVICE_INFO, REMO_FIRMWARE_VERSION};
    use crate::proto::{Command, RunState, TrackingSpeed};
    use crate::test_support::{
        FIRMWARE_6_0_4_11, FakeConnector, FakeTransport, SLEEPING_STATUS, hex,
    };

    fn worker(commands: Vec<CameraCommand>) -> (Arc<Mutex<CameraState>>, Worker<FakeConnector>) {
        let (sender, receiver) = mpsc::channel();
        for command in commands {
            sender.send(command).expect("the receiver is alive");
        }
        let state = Arc::new(Mutex::new(CameraState::default()));
        let worker = Worker {
            commands: receiver,
            connector: FakeConnector,
            presets: PresetStore::in_memory(),
            shared: SharedState::new(Box::new(|| {}), Arc::clone(&state)),
        };
        (state, worker)
    }

    fn camera() -> Session<FakeTransport> {
        Session::new(
            FakeTransport::default()
                .with_reply(REMO_DEVICE_INFO, Vec::new())
                .with_reply(REMO_FIRMWARE_VERSION, hex(FIRMWARE_6_0_4_11))
                .with_status(hex(SLEEPING_STATUS)),
        )
    }

    #[test]
    fn connects_reads_the_camera_and_stops_when_the_app_closes() {
        let (state, mut worker) = worker(Vec::new());
        assert_eq!(worker.attend(camera()), SessionEnd::Shutdown);
        let state = state.lock().expect("no panics while held");
        assert_eq!(
            state.connection,
            Connection::Connected {
                model: "OBSBOT Tiny 2"
            }
        );
        assert_eq!(
            state.firmware.map(|version| version.to_string()),
            Some("6.0.4.11".to_owned())
        );
        assert_eq!(state.run_state, Some(RunState::Asleep));
    }

    #[test]
    fn sends_queued_commands_and_remembers_unreported_settings() {
        let speed = Command::TrackingSpeed(TrackingSpeed::Sport);
        let (state, mut worker) = worker(vec![CameraCommand::Send(speed)]);
        let mut session = camera();
        let changes_status = worker
            .handle(CameraCommand::Send(speed), &mut session)
            .expect("the fake accepts writes");
        assert!(!changes_status);
        assert_eq!(
            state.lock().expect("no panics while held").tracking_speed,
            Some(TrackingSpeed::Sport)
        );
        let writes = session.bus().transport().writes();
        let expected = speed.to_write(0).expect("tracking speed encodes");
        assert_eq!(
            writes.last().map(|(address, _)| address.selector),
            Some(expected.selector)
        );
    }
}
