use super::camera_error::CameraError;
use crate::proto::{ImageControl, UnitKind, UvcGet, VideoControlUnits};
use crate::usb::{ControlAddress, ControlTransport};

pub(crate) struct ControlBus<T> {
    transport: T,
    units: VideoControlUnits,
}

impl<T: ControlTransport> ControlBus<T> {
    pub(crate) fn address(
        &self,
        selector: u8,
        unit: UnitKind,
    ) -> Result<ControlAddress, CameraError> {
        let unit = self
            .units
            .id(unit)
            .ok_or(CameraError::Unsupported("picture controls"))?;
        Ok(ControlAddress { selector, unit })
    }

    pub(crate) fn get(
        &self,
        address: ControlAddress,
        buffer: &mut [u8],
        request: UvcGet,
    ) -> Result<usize, CameraError> {
        Ok(self.transport.get(address, buffer, request)?)
    }

    pub(crate) fn new(transport: T) -> Self {
        let descriptors = transport.class_descriptors();
        let units = VideoControlUnits::parse(descriptors.iter().map(Vec::as_slice));
        log::debug!("video control units: {units:?}");
        Self { transport, units }
    }

    pub(crate) fn product_id(&self) -> u16 {
        self.transport.product_id()
    }

    pub(crate) fn set(&self, address: ControlAddress, data: &[u8]) -> Result<(), CameraError> {
        Ok(self.transport.set(address, data)?)
    }

    pub(crate) fn supports(&self, control: ImageControl) -> bool {
        self.units.supports(control)
    }

    #[cfg(test)]
    pub(crate) fn transport(&self) -> &T {
        &self.transport
    }

    #[cfg(test)]
    pub(crate) fn units(&self) -> VideoControlUnits {
        self.units
    }
}
