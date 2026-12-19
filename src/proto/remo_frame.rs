use super::crc::crc16_usb;
use super::frame_kind::FrameKind;
use super::proto_error::ProtoError;
use super::wire::EXTENSION_UNIT_PAYLOAD_LENGTH;

const MAGIC: u8 = 0xAA;
const HEADER_LENGTH_BYTE: u8 = 12;
const HEADER_LENGTH: usize = HEADER_LENGTH_BYTE as usize;
const BLOCK_HEADER_LENGTH: usize = 4;
const MAX_PAYLOAD: usize = EXTENSION_UNIT_PAYLOAD_LENGTH - HEADER_LENGTH - BLOCK_HEADER_LENGTH;
const FLAG_BASE: u8 = 0x01;
const FLAG_HAS_PAYLOAD: u8 = 0x20;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RemoFrame {
    pub(crate) command: u16,
    pub(crate) destination: u8,
    pub(crate) kind: FrameKind,
    pub(crate) payload: Vec<u8>,
    pub(crate) sequence: u16,
    pub(crate) source: u8,
}

impl RemoFrame {
    pub(crate) fn decode(raw: &[u8]) -> Result<Self, ProtoError> {
        if raw.len() < HEADER_LENGTH {
            return Err(ProtoError::Truncated);
        }
        if raw[0] != MAGIC {
            return Err(ProtoError::BadMagic);
        }
        let mut header = [0u8; HEADER_LENGTH];
        header.copy_from_slice(&raw[..HEADER_LENGTH]);
        let header_crc = u16::from_le_bytes([header[6], header[7]]);
        header[6] = 0;
        header[7] = 0;
        if crc16_usb(&header) != header_crc {
            return Err(ProtoError::BadChecksum);
        }
        let kind = FrameKind::from_wire((raw[1] >> 2) & 0x03).ok_or(ProtoError::BadMagic)?;
        let payload = if raw[1] & FLAG_HAS_PAYLOAD == 0 {
            Vec::new()
        } else {
            decode_payload_block(&raw[HEADER_LENGTH..])?
        };
        Ok(Self {
            command: u16::from_le_bytes([raw[10], raw[11]]),
            destination: raw[9],
            kind,
            payload,
            sequence: u16::from_le_bytes([raw[2], raw[3]]),
            source: raw[8],
        })
    }

    pub(crate) fn encode(&self) -> Result<[u8; EXTENSION_UNIT_PAYLOAD_LENGTH], ProtoError> {
        if self.payload.len() > MAX_PAYLOAD {
            return Err(ProtoError::PayloadTooLong);
        }
        let mut out = [0u8; EXTENSION_UNIT_PAYLOAD_LENGTH];
        let has_payload = !self.payload.is_empty();
        out[0] = MAGIC;
        out[1] =
            FLAG_BASE | (self.kind.wire() << 2) | if has_payload { FLAG_HAS_PAYLOAD } else { 0 };
        out[2..4].copy_from_slice(&self.sequence.to_le_bytes());
        out[4] = HEADER_LENGTH_BYTE;
        out[8] = self.source;
        out[9] = self.destination;
        out[10..12].copy_from_slice(&self.command.to_le_bytes());
        let header_crc = crc16_usb(&out[..HEADER_LENGTH]);
        out[6..8].copy_from_slice(&header_crc.to_le_bytes());

        if has_payload {
            let block_end = HEADER_LENGTH + BLOCK_HEADER_LENGTH + self.payload.len();
            let length =
                u16::try_from(self.payload.len()).map_err(|_| ProtoError::PayloadTooLong)?;
            out[12..14].copy_from_slice(&length.to_le_bytes());
            out[16..block_end].copy_from_slice(&self.payload);
            let block_crc = crc16_usb(&out[HEADER_LENGTH..block_end]);
            out[14..16].copy_from_slice(&block_crc.to_le_bytes());
        }
        Ok(out)
    }

    pub(crate) fn payload_u32(&self) -> Result<u32, ProtoError> {
        match self.payload.as_slice() {
            [first, second, third, fourth, ..] => {
                Ok(u32::from_le_bytes([*first, *second, *third, *fourth]))
            }
            _ => Err(ProtoError::Truncated),
        }
    }
}

fn decode_payload_block(block: &[u8]) -> Result<Vec<u8>, ProtoError> {
    if block.len() < BLOCK_HEADER_LENGTH {
        return Err(ProtoError::Truncated);
    }
    let length = usize::from(u16::from_le_bytes([block[0], block[1]]));
    let end = BLOCK_HEADER_LENGTH + length;
    if block.len() < end {
        return Err(ProtoError::Truncated);
    }
    let expected = u16::from_le_bytes([block[2], block[3]]);
    let mut checked = block[..end].to_vec();
    checked[2] = 0;
    checked[3] = 0;
    if crc16_usb(&checked) != expected {
        return Err(ProtoError::BadChecksum);
    }
    Ok(block[BLOCK_HEADER_LENGTH..end].to_vec())
}

#[cfg(test)]
mod tests {
    use super::{FrameKind, RemoFrame};
    use crate::proto::proto_error::ProtoError;
    use crate::proto::wire::{
        REMO_ADDRESS_AI, REMO_ADDRESS_HOST, REMO_ADDRESS_SYSTEM, REMO_DEVICE_INFO,
        REMO_FACE_EXPOSURE_READ, REMO_GIMBAL_ANGLE, REMO_GIMBAL_SPEED, REMO_GIMBAL_STATE,
        REMO_GIMBAL_STOP, REMO_MIRROR_READ, REMO_TRACK_SPEED, REMO_ZONE_TRACKING,
    };

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|index| {
                u8::from_str_radix(&text[index..index + 2], 16).expect("test vectors are valid hex")
            })
            .collect()
    }

    fn frame(command: u16, destination: u8, sequence: u16) -> RemoFrame {
        RemoFrame {
            command,
            destination,
            kind: FrameKind::Write,
            payload: Vec::new(),
            sequence,
            source: REMO_ADDRESS_HOST,
        }
    }

    fn assert_encodes_to_capture(captured_prefix: &str, frame: &RemoFrame) {
        let encoded = frame.encode().expect("frame fits");
        let expected = hex(captured_prefix);
        assert_eq!(&encoded[..expected.len()], expected.as_slice());
        assert!(encoded[expected.len()..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn encodes_the_device_info_query_byte_for_byte() {
        let query = RemoFrame {
            kind: FrameKind::Query,
            ..frame(REMO_DEVICE_INFO, REMO_ADDRESS_SYSTEM, 0)
        };
        assert_encodes_to_capture("aa0100000c00915c0a0d0818", &query);
    }

    #[test]
    fn encodes_tracking_speed_writes_byte_for_byte() {
        let mut sport_slow = frame(REMO_TRACK_SPEED, REMO_ADDRESS_AI, 5);
        sport_slow.payload = vec![1];
        assert_encodes_to_capture("aa2505000c001b720a044409010027ff01", &sport_slow);

        let mut lazy = frame(REMO_TRACK_SPEED, REMO_ADDRESS_AI, 6);
        lazy.payload = vec![0];
        assert_encodes_to_capture("aa2506000c00eb7d0a0444090100e63f00", &lazy);
    }

    #[test]
    fn encodes_zone_tracking_writes_byte_for_byte() {
        let mut zone_tracking_on = frame(REMO_ZONE_TRACKING, REMO_ADDRESS_AI, 7);
        zone_tracking_on.payload = vec![1];
        assert_encodes_to_capture("aa2507000c002a820a048450010027ff01", &zone_tracking_on);
    }

    #[test]
    fn encodes_gimbal_commands_byte_for_byte() {
        let mut speed = frame(REMO_GIMBAL_SPEED, REMO_ADDRESS_AI, 10);
        speed.payload = [0.0f32, 0.0, 40.0]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        assert_encodes_to_capture(
            "aa250a000c00baaf0a0484640c00ddfb000000000000000000002042",
            &speed,
        );

        let stop = frame(REMO_GIMBAL_STOP, REMO_ADDRESS_AI, 11);
        assert_encodes_to_capture("aa050b000c00616b0a040467", &stop);

        let mut center = frame(REMO_GIMBAL_ANGLE, REMO_ADDRESS_AI, 13);
        center.payload = vec![0; 12];
        assert_encodes_to_capture("aa250d000c005b750a0444640c00440a", &center);

        let state = RemoFrame {
            kind: FrameKind::Query,
            ..frame(REMO_GIMBAL_STATE, REMO_ADDRESS_AI, 9)
        };
        assert_encodes_to_capture("aa0109000c0014510a040466", &state);
    }

    #[test]
    fn decodes_a_captured_gimbal_state_response() {
        let raw = hex(concat!(
            "aa2909000c00f6da040a0466180019af0c0050041efe00004a0300000000",
            "010003005700b08757000000000000000000010100000000000000000000"
        ));
        let reply = RemoFrame::decode(&raw).expect("captured frame is valid");
        assert_eq!(reply.kind, FrameKind::Response);
        assert_eq!(reply.sequence, 9);
        assert_eq!(
            (reply.source, reply.destination),
            (REMO_ADDRESS_AI, REMO_ADDRESS_HOST)
        );
        assert_eq!(reply.command, REMO_GIMBAL_STATE);
        assert_eq!(reply.payload.len(), 24);
        assert_eq!(&reply.payload[8..10], &[0x4A, 0x03]);
    }

    #[test]
    fn reads_captured_face_exposure_and_mirror_replies_as_u32() {
        let face_on = hex("aa2907000c00a5f4020a42220400bffb01000000");
        let mirror_off = hex("aa2908000c002417020a02180400be0700000000");
        let face = RemoFrame::decode(&face_on).expect("captured frame is valid");
        let mirror = RemoFrame::decode(&mirror_off).expect("captured frame is valid");
        assert_eq!(face.command, REMO_FACE_EXPOSURE_READ);
        assert_eq!(face.payload_u32(), Ok(1));
        assert_eq!(mirror.command, REMO_MIRROR_READ);
        assert_eq!(mirror.payload_u32(), Ok(0));
    }

    #[test]
    fn yields_no_value_from_the_error_reply_a_sleeping_camera_sends() {
        let raw = hex(concat!(
            "aa8907001000c534020a422200021fb60b04000600000000000000000000",
            "000000000000000000000000000000000000000000000000000000000000"
        ));
        assert!(
            RemoFrame::decode(&raw)
                .and_then(|reply| reply.payload_u32())
                .is_err()
        );
    }

    #[test]
    fn rejects_a_corrupted_payload() {
        let mut raw = hex("aa2505000c001b720a044409010027ff01");
        raw[16] = 2;
        assert_eq!(RemoFrame::decode(&raw), Err(ProtoError::BadChecksum));
    }

    #[test]
    fn rejects_a_corrupted_header() {
        let mut raw = hex("aa0100000c00915c0a0d0818");
        raw[9] = 0x04;
        assert_eq!(RemoFrame::decode(&raw), Err(ProtoError::BadChecksum));
    }

    #[test]
    fn round_trips_its_own_encoding() {
        let mut original = frame(REMO_TRACK_SPEED, REMO_ADDRESS_AI, 0xBEEF);
        original.payload = vec![3];
        let encoded = original.encode().expect("frame fits");
        assert_eq!(RemoFrame::decode(&encoded), Ok(original));
    }

    #[test]
    fn refuses_a_payload_larger_than_one_transfer() {
        let mut oversized = frame(REMO_TRACK_SPEED, REMO_ADDRESS_AI, 0);
        oversized.payload = vec![0; 45];
        assert_eq!(oversized.encode(), Err(ProtoError::PayloadTooLong));
    }
}
