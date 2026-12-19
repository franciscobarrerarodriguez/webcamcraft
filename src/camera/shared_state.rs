use std::sync::{Arc, Mutex, PoisonError};

use super::camera_state::CameraState;

pub(crate) struct SharedState {
    repaint: Box<dyn Fn() + Send>,
    state: Arc<Mutex<CameraState>>,
}

impl SharedState {
    pub(crate) fn new(repaint: Box<dyn Fn() + Send>, state: Arc<Mutex<CameraState>>) -> Self {
        Self { repaint, state }
    }

    pub(crate) fn read<Value>(&self, reader: impl FnOnce(&CameraState) -> Value) -> Value {
        reader(&self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub(crate) fn update<Value>(&self, mutate: impl FnOnce(&mut CameraState) -> Value) -> Value {
        let result = mutate(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner));
        (self.repaint)();
        result
    }
}
