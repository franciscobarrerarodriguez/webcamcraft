use super::connector::Connector;
use super::usb_error::UsbError;
use super::uvc_interface::UvcInterface;
use crate::proto::wire::OBSBOT_VENDOR_ID;

pub(crate) struct UsbConnector;

impl Connector for UsbConnector {
    type Transport = UvcInterface;

    fn open(&self) -> Result<Option<UvcInterface>, UsbError> {
        UvcInterface::open_first(OBSBOT_VENDOR_ID)
    }
}
