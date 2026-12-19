use super::camera_error::CameraError;
use super::control_bus::ControlBus;
use super::remo_channel::RemoChannel;
use crate::proto::wire::{
    EXTENSION_UNIT_PAYLOAD_LENGTH, EXTENSION_UNIT_SELECTOR_DIRECT, REMO_ADDRESS_AI,
    REMO_ADDRESS_CAMERA, REMO_ADDRESS_SYSTEM, REMO_DEVICE_INFO, REMO_FACE_EXPOSURE_READ,
    REMO_FIRMWARE_VERSION, REMO_GIMBAL_STATE, REMO_MIRROR_READ, TINY_2_PRODUCT_ID,
};
use crate::proto::{
    CameraStatus, Command, FirmwareVersion, GimbalAngles, ProtoError, UnitKind, UvcGet,
};
use crate::usb::ControlTransport;

pub(crate) struct Session<T> {
    bus: ControlBus<T>,
    remo: RemoChannel,
}

impl<T: ControlTransport> Session<T> {
    pub(crate) fn bus(&self) -> &ControlBus<T> {
        &self.bus
    }

    #[cfg(test)]
    pub(crate) fn camera_terminal_zoom(&self) -> Result<u16, CameraError> {
        let address = self.bus.address(
            crate::proto::wire::CT_ZOOM_ABSOLUTE,
            UnitKind::CameraTerminal,
        )?;
        let mut raw = [0u8; 2];
        match self.bus.get(address, &mut raw, UvcGet::Current)? {
            2 => Ok(u16::from_le_bytes(raw)),
            _ => Err(ProtoError::Truncated.into()),
        }
    }

    pub(crate) fn execute(&mut self, command: Command) -> Result<(), CameraError> {
        let write = command.to_write(self.remo.next_sequence())?;
        let address = self.bus.address(write.selector, write.unit)?;
        self.bus.set(address, &write.data)
    }

    pub(crate) fn face_exposure(&mut self) -> Result<bool, CameraError> {
        let reply = self
            .remo
            .query(&self.bus, REMO_FACE_EXPOSURE_READ, REMO_ADDRESS_CAMERA)?;
        Ok(reply.payload_u32()? != 0)
    }

    pub(crate) fn firmware_version(&mut self) -> Result<FirmwareVersion, CameraError> {
        let reply = self
            .remo
            .query(&self.bus, REMO_FIRMWARE_VERSION, REMO_ADDRESS_SYSTEM)?;
        Ok(FirmwareVersion::from_reply(&reply.payload)?)
    }

    pub(crate) fn gimbal_angles(&mut self) -> Result<GimbalAngles, CameraError> {
        let reply = self
            .remo
            .query(&self.bus, REMO_GIMBAL_STATE, REMO_ADDRESS_AI)?;
        Ok(GimbalAngles::from_state_reply(&reply.payload)?)
    }

    pub(crate) fn greet(&mut self) -> Result<(), CameraError> {
        self.remo
            .query(&self.bus, REMO_DEVICE_INFO, REMO_ADDRESS_SYSTEM)
            .map(|_| ())
    }

    pub(crate) fn mirror(&mut self) -> Result<bool, CameraError> {
        match self
            .remo
            .query(&self.bus, REMO_MIRROR_READ, REMO_ADDRESS_CAMERA)?
            .payload_u32()?
        {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(CameraError::Protocol(ProtoError::UnexpectedReply)),
        }
    }

    pub(crate) fn model(&self) -> &'static str {
        if self.bus.product_id() == TINY_2_PRODUCT_ID {
            "OBSBOT Tiny 2"
        } else {
            "OBSBOT camera"
        }
    }

    pub(crate) fn new(transport: T) -> Self {
        Self {
            bus: ControlBus::new(transport),
            remo: RemoChannel::default(),
        }
    }

    pub(crate) fn status(&self) -> Result<CameraStatus, CameraError> {
        let address = self
            .bus
            .address(EXTENSION_UNIT_SELECTOR_DIRECT, UnitKind::Extension)?;
        let mut raw = [0u8; EXTENSION_UNIT_PAYLOAD_LENGTH];
        let length = self.bus.get(address, &mut raw, UvcGet::Current)?;
        Ok(CameraStatus::parse(&raw[..length])?)
    }
}

#[cfg(test)]
mod tests {
    use super::Session;
    use crate::proto::wire::{EXTENSION_UNIT_SELECTOR_DIRECT, REMO_FIRMWARE_VERSION};
    use crate::proto::{Command, Fov, RunState};
    use crate::test_support::{FIRMWARE_6_0_4_11, FakeTransport, SLEEPING_STATUS, hex};

    #[test]
    fn reads_the_status_block_from_the_direct_selector() {
        let session = Session::new(FakeTransport::default().with_status(hex(SLEEPING_STATUS)));
        let status = session.status().expect("the fake holds a captured block");
        assert_eq!(status.fov, Some(Fov::Wide));
        assert_eq!(status.run_state, Some(RunState::Asleep));
    }

    #[test]
    fn reads_the_firmware_version_through_a_remo_query() {
        let transport =
            FakeTransport::default().with_reply(REMO_FIRMWARE_VERSION, hex(FIRMWARE_6_0_4_11));
        let mut session = Session::new(transport);
        let version = session.firmware_version().expect("the fake answers");
        assert_eq!(version.to_string(), "6.0.4.11");
    }

    #[test]
    fn writes_a_command_exactly_as_the_protocol_encodes_it() {
        let mut session = Session::new(FakeTransport::default());
        session
            .execute(Command::Hdr(true))
            .expect("the fake accepts writes");
        let writes = session.bus().transport().writes();
        let expected = Command::Hdr(true).to_write(0).expect("hdr encodes");
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].0.selector, EXTENSION_UNIT_SELECTOR_DIRECT);
        assert_eq!(writes[0].1, expected.data);
    }

    #[test]
    fn names_the_tiny_2_by_its_product_id() {
        assert_eq!(
            Session::new(FakeTransport::default()).model(),
            "OBSBOT Tiny 2"
        );
    }
}
