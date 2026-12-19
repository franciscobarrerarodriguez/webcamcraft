use std::fmt;

use crate::proto::ProtoError;
use crate::usb::UsbError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CameraError {
    Protocol(ProtoError),
    Unsupported(&'static str),
    Usb(UsbError),
}

impl CameraError {
    pub(crate) fn is_disconnect(self) -> bool {
        matches!(self, Self::Usb(error) if error.is_disconnect())
    }
}

impl fmt::Display for CameraError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protocol(error) => write!(f, "camera protocol: {error}"),
            Self::Unsupported(what) => write!(f, "camera does not support {what}"),
            Self::Usb(error) => write!(f, "USB: {error}"),
        }
    }
}

impl std::error::Error for CameraError {}

impl From<ProtoError> for CameraError {
    fn from(error: ProtoError) -> Self {
        Self::Protocol(error)
    }
}

impl From<UsbError> for CameraError {
    fn from(error: UsbError) -> Self {
        Self::Usb(error)
    }
}
