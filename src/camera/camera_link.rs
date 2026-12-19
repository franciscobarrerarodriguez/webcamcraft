use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use super::camera_command::CameraCommand;
use super::camera_state::CameraState;
use super::connection::Connection;
use super::preset_store::PresetStore;
use super::shared_state::SharedState;
use super::worker::Worker;
use crate::usb::UsbConnector;

pub(crate) struct CameraLink {
    commands: Option<Sender<CameraCommand>>,
    shared: Arc<Mutex<CameraState>>,
    worker: Option<JoinHandle<()>>,
}

impl CameraLink {
    pub(crate) fn send(&self, command: CameraCommand) {
        if let Some(commands) = &self.commands {
            let _ = commands.send(command);
        }
    }

    pub(crate) fn snapshot(&self) -> CameraState {
        self.shared
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn spawn(repaint: impl Fn() + Send + 'static) -> Self {
        let (commands, receiver) = mpsc::channel();
        let shared = Arc::new(Mutex::new(CameraState::default()));
        let worker_shared = Arc::clone(&shared);
        let worker = thread::Builder::new().name("camera".into()).spawn(move || {
            Worker {
                commands: receiver,
                connector: UsbConnector,
                presets: PresetStore::load(),
                shared: SharedState::new(Box::new(repaint), worker_shared),
            }
            .run();
        });
        let worker = match worker {
            Ok(handle) => Some(handle),
            Err(error) => {
                log::error!("could not start the camera thread: {error}");
                let mut state = shared.lock().unwrap_or_else(PoisonError::into_inner);
                state.connection = Connection::Failed(format!("camera thread: {error}"));
                None
            }
        };
        Self {
            commands: Some(commands),
            shared,
            worker,
        }
    }
}

impl Drop for CameraLink {
    fn drop(&mut self) {
        self.commands = None;
        if let Some(worker) = self.worker.take()
            && worker.join().is_err()
        {
            log::error!("camera thread panicked");
        }
    }
}
