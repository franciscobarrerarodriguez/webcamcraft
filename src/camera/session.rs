use std::thread;
use std::time::{Duration, Instant};

use super::camera_error::CameraError;
use super::image_control_state::ImageControlState;
use crate::proto::wire::{
    EXTENSION_UNIT_PAYLOAD_LENGTH, EXTENSION_UNIT_SELECTOR_DIRECT, EXTENSION_UNIT_SELECTOR_REMO,
    REMO_ADDRESS_AI, REMO_ADDRESS_CAMERA, REMO_ADDRESS_SYSTEM, REMO_DEVICE_INFO,
    REMO_FACE_EXPOSURE_READ, REMO_FIRMWARE_VERSION, REMO_GIMBAL_STATE, REMO_MIRROR_READ,
    TINY_2_PRODUCT_ID,
};
use crate::proto::{
    CameraStatus, Command, ControlStyle, FirmwareVersion, FrameKind, GimbalAngles, ImageControl,
    ProtoError, RemoFrame, UnitKind, UvcGet, VideoControlUnits, remo_query,
};
use crate::usb::{ControlAddress, UvcInterface};

const QUERY_ATTEMPTS: usize = 3;
const REPLY_WAIT: Duration = Duration::from_millis(150);
const REPLY_POLL: Duration = Duration::from_millis(5);

pub(crate) struct Session {
    interface: UvcInterface,
    sequence: u16,
    units: VideoControlUnits,
}

impl Session {
    fn address(&self, selector: u8, unit: UnitKind) -> Result<ControlAddress, CameraError> {
        let unit = self
            .units
            .id(unit)
            .ok_or(CameraError::Unsupported("picture controls"))?;
        Ok(ControlAddress { selector, unit })
    }

    #[cfg(test)]
    pub(crate) fn camera_terminal_zoom(&self) -> Result<u16, CameraError> {
        let address = self.address(
            crate::proto::wire::CT_ZOOM_ABSOLUTE,
            UnitKind::CameraTerminal,
        )?;
        let mut raw = [0u8; 2];
        match self.interface.get(address, &mut raw, UvcGet::Current)? {
            2 => Ok(u16::from_le_bytes(raw)),
            _ => Err(ProtoError::Truncated.into()),
        }
    }

    pub(crate) fn execute(&mut self, command: Command) -> Result<(), CameraError> {
        let sequence = self.next_sequence();
        let write = command.to_write(sequence)?;
        let address = self.address(write.selector, write.unit)?;
        self.interface.set(address, &write.data)?;
        Ok(())
    }

    pub(crate) fn face_exposure(&mut self) -> Result<bool, CameraError> {
        let reply = self.query(REMO_FACE_EXPOSURE_READ, REMO_ADDRESS_CAMERA)?;
        Ok(reply.payload_u32()? != 0)
    }

    pub(crate) fn firmware_version(&mut self) -> Result<FirmwareVersion, CameraError> {
        let reply = self.query(REMO_FIRMWARE_VERSION, REMO_ADDRESS_SYSTEM)?;
        Ok(FirmwareVersion::from_reply(&reply.payload)?)
    }

    pub(crate) fn gimbal_angles(&mut self) -> Result<GimbalAngles, CameraError> {
        let reply = self.query(REMO_GIMBAL_STATE, REMO_ADDRESS_AI)?;
        Ok(GimbalAngles::from_state_reply(&reply.payload)?)
    }

    pub(crate) fn greet(&mut self) -> Result<(), CameraError> {
        self.query(REMO_DEVICE_INFO, REMO_ADDRESS_SYSTEM)
            .map(|_| ())
    }

    pub(crate) fn mirror(&mut self) -> Result<bool, CameraError> {
        match self
            .query(REMO_MIRROR_READ, REMO_ADDRESS_CAMERA)?
            .payload_u32()?
        {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(CameraError::Protocol(ProtoError::UnexpectedReply)),
        }
    }

    pub(crate) fn model(&self) -> &'static str {
        if self.interface.product_id() == TINY_2_PRODUCT_ID {
            "OBSBOT Tiny 2"
        } else {
            "OBSBOT camera"
        }
    }

    pub(crate) fn new(interface: UvcInterface) -> Self {
        let descriptors = interface.class_descriptors();
        let units = VideoControlUnits::parse(descriptors.iter().map(Vec::as_slice));
        log::debug!("video control units: {units:?}");
        Self {
            interface,
            sequence: 0,
            units,
        }
    }

    fn next_sequence(&mut self) -> u16 {
        let sequence = self.sequence;
        self.sequence = self.sequence.wrapping_add(1);
        sequence
    }

    fn query(&mut self, command: u16, destination: u8) -> Result<RemoFrame, CameraError> {
        let address = self.address(EXTENSION_UNIT_SELECTOR_REMO, UnitKind::Extension)?;
        for _ in 0..QUERY_ATTEMPTS {
            let sequence = self.next_sequence();
            self.interface
                .set(address, &remo_query(destination, command, sequence)?)?;
            let sent = Instant::now();
            while sent.elapsed() < REPLY_WAIT {
                let mut raw = [0u8; EXTENSION_UNIT_PAYLOAD_LENGTH];
                let length = self.interface.get(address, &mut raw, UvcGet::Current)?;
                if let Ok(reply) = RemoFrame::decode(&raw[..length])
                    && reply.kind == FrameKind::Response
                    && reply.sequence == sequence
                    && reply.command == command
                {
                    return Ok(reply);
                }
                thread::sleep(REPLY_POLL);
            }
        }
        Err(ProtoError::UnexpectedReply.into())
    }

    pub(crate) fn read_image_control(
        &self,
        control: ImageControl,
    ) -> Result<ImageControlState, CameraError> {
        let value = self.read_value(control, UvcGet::Current)?;
        let optional = |request| self.read_value(control, request).ok();
        let (min, max, step) = match control.style() {
            ControlStyle::Slider => (
                optional(UvcGet::Minimum).unwrap_or(value),
                optional(UvcGet::Maximum).unwrap_or(value),
                optional(UvcGet::Resolution).unwrap_or(1).max(1),
            ),
            ControlStyle::Choice(_) | ControlStyle::Toggle => {
                (0, 1, optional(UvcGet::Resolution).unwrap_or(0))
            }
        };
        Ok(ImageControlState {
            control,
            default: optional(UvcGet::Default).unwrap_or(value),
            max,
            min,
            step,
            value,
        })
    }

    fn read_value(&self, control: ImageControl, request: UvcGet) -> Result<i32, CameraError> {
        let address = self.address(control.selector(), control.unit())?;
        let mut raw = [0u8; 4];
        let length = self
            .interface
            .get(address, &mut raw[..control.size()], request)?;
        control
            .decode(&raw[..length])
            .ok_or(CameraError::Protocol(ProtoError::Truncated))
    }

    pub(crate) fn status(&self) -> Result<CameraStatus, CameraError> {
        let address = self.address(EXTENSION_UNIT_SELECTOR_DIRECT, UnitKind::Extension)?;
        let mut raw = [0u8; EXTENSION_UNIT_PAYLOAD_LENGTH];
        let length = self.interface.get(address, &mut raw, UvcGet::Current)?;
        Ok(CameraStatus::parse(&raw[..length])?)
    }

    pub(crate) fn supported_image_controls(&self) -> Vec<ImageControl> {
        ImageControl::ALL
            .into_iter()
            .filter(|&control| self.units.supports(control))
            .collect()
    }

    #[cfg(test)]
    pub(crate) fn units(&self) -> VideoControlUnits {
        self.units
    }

    pub(crate) fn write_image_control(
        &self,
        control: ImageControl,
        value: i32,
    ) -> Result<(), CameraError> {
        let address = self.address(control.selector(), control.unit())?;
        self.interface.set(address, &control.encode(value))?;
        Ok(())
    }
}
