use super::control_transport::ControlTransport;
use super::usb_error::UsbError;

pub(crate) trait Connector {
    type Transport: ControlTransport;

    fn open(&self) -> Result<Option<Self::Transport>, UsbError>;
}
