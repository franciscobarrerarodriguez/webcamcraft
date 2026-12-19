use std::cell::{Ref, RefCell};
use std::collections::HashMap;

use crate::proto::wire::{
    EXTENSION_UNIT_SELECTOR_DIRECT, EXTENSION_UNIT_SELECTOR_REMO, FALLBACK_EXTENSION_UNIT_ID,
    TINY_2_PRODUCT_ID,
};
use crate::proto::{FrameKind, RemoFrame, UvcGet};
use crate::usb::{ControlAddress, ControlTransport, UsbError};

#[derive(Default)]
pub(crate) struct FakeTransport {
    pending_reply: RefCell<Vec<u8>>,
    replies: HashMap<u16, Vec<u8>>,
    status: Vec<u8>,
    writes: RefCell<Vec<(ControlAddress, Vec<u8>)>>,
}

impl FakeTransport {
    fn is_extension(address: ControlAddress, selector: u8) -> bool {
        address.unit == FALLBACK_EXTENSION_UNIT_ID && address.selector == selector
    }

    pub(crate) fn with_reply(mut self, command: u16, payload: Vec<u8>) -> Self {
        self.replies.insert(command, payload);
        self
    }

    pub(crate) fn with_status(mut self, status: Vec<u8>) -> Self {
        self.status = status;
        self
    }

    pub(crate) fn writes(&self) -> Ref<'_, Vec<(ControlAddress, Vec<u8>)>> {
        self.writes.borrow()
    }
}

impl ControlTransport for FakeTransport {
    fn class_descriptors(&self) -> Vec<Vec<u8>> {
        Vec::new()
    }

    fn get(
        &self,
        address: ControlAddress,
        buffer: &mut [u8],
        _request: UvcGet,
    ) -> Result<usize, UsbError> {
        let source = if Self::is_extension(address, EXTENSION_UNIT_SELECTOR_DIRECT) {
            self.status.clone()
        } else if Self::is_extension(address, EXTENSION_UNIT_SELECTOR_REMO) {
            self.pending_reply.borrow().clone()
        } else {
            Vec::new()
        };
        let length = source.len().min(buffer.len());
        buffer[..length].copy_from_slice(&source[..length]);
        Ok(length)
    }

    fn product_id(&self) -> u16 {
        TINY_2_PRODUCT_ID
    }

    fn set(&self, address: ControlAddress, data: &[u8]) -> Result<(), UsbError> {
        self.writes.borrow_mut().push((address, data.to_vec()));
        if Self::is_extension(address, EXTENSION_UNIT_SELECTOR_REMO)
            && let Ok(query) = RemoFrame::decode(data)
            && let Some(payload) = self.replies.get(&query.command)
        {
            let reply = RemoFrame {
                command: query.command,
                destination: query.source,
                kind: FrameKind::Response,
                payload: payload.clone(),
                sequence: query.sequence,
                source: query.destination,
            };
            *self.pending_reply.borrow_mut() = reply
                .encode()
                .expect("test replies fit one transfer")
                .to_vec();
        }
        Ok(())
    }
}
