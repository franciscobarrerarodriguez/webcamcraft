use super::control_address::ControlAddress;
use super::usb_error::UsbError;
use crate::proto::UvcGet;

pub(crate) trait ControlTransport {
    fn class_descriptors(&self) -> Vec<Vec<u8>>;

    fn get(
        &self,
        address: ControlAddress,
        buffer: &mut [u8],
        request: UvcGet,
    ) -> Result<usize, UsbError>;

    fn product_id(&self) -> u16;

    fn set(&self, address: ControlAddress, data: &[u8]) -> Result<(), UsbError>;
}
