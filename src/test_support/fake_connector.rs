use super::fake_transport::FakeTransport;
use crate::usb::{Connector, UsbError};

pub(crate) struct FakeConnector;

impl Connector for FakeConnector {
    type Transport = FakeTransport;

    fn open(&self) -> Result<Option<FakeTransport>, UsbError> {
        Ok(None)
    }
}
