use super::proto_error::ProtoError;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GimbalAngles {
    pub(crate) pitch: f32,
    pub(crate) roll: f32,
    pub(crate) yaw: f32,
}

impl GimbalAngles {
    pub(crate) fn from_state_reply(payload: &[u8]) -> Result<Self, ProtoError> {
        let tenth = |index: usize| -> Result<f32, ProtoError> {
            let offset = index * 2;
            let bytes = payload
                .get(offset..offset + 2)
                .ok_or(ProtoError::Truncated)?;
            Ok(f32::from(i16::from_le_bytes([bytes[0], bytes[1]])) / 10.0)
        };
        Ok(Self {
            pitch: tenth(4)?,
            roll: tenth(3)?,
            yaw: tenth(5)?,
        })
    }

    pub(crate) fn to_payload(self) -> Vec<u8> {
        [self.roll, self.pitch, self.yaw]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::GimbalAngles;

    #[test]
    fn reads_the_motor_triple_from_a_captured_sleep_posture() {
        let payload = [
            0x0c, 0x00, 0x50, 0x04, 0x1e, 0xfe, 0x00, 0x00, 0x4a, 0x03, 0x00, 0x00, 0x00, 0x00,
            0x01, 0x00, 0x03, 0x00, 0x57, 0x00, 0xb0, 0x87, 0x57, 0x00,
        ];
        let angles = GimbalAngles::from_state_reply(&payload).expect("payload is complete");
        assert_eq!(
            angles,
            GimbalAngles {
                pitch: 84.2,
                roll: 0.0,
                yaw: 0.0
            }
        );
    }

    #[test]
    fn reads_negative_tenths_after_centering() {
        let payload = [
            0x08, 0x00, 0xd9, 0x00, 0x1e, 0xfe, 0x00, 0x00, 0xff, 0xff, 0xfd, 0xff, 0x03, 0x00,
            0xfe, 0xff, 0x07, 0x00, 0x60, 0x00, 0x54, 0x00, 0x00, 0x00,
        ];
        let angles = GimbalAngles::from_state_reply(&payload).expect("payload is complete");
        assert_eq!(
            angles,
            GimbalAngles {
                pitch: -0.1,
                roll: 0.0,
                yaw: -0.3
            }
        );
    }

    #[test]
    fn rejects_a_short_reply() {
        assert!(GimbalAngles::from_state_reply(&[0; 10]).is_err());
    }

    #[test]
    fn lays_out_the_payload_as_roll_pitch_yaw() {
        let yaw_only = GimbalAngles {
            pitch: 0.0,
            roll: 0.0,
            yaw: 40.0,
        };
        let mut expected = vec![0u8; 8];
        expected.extend_from_slice(&40.0f32.to_le_bytes());
        assert_eq!(yaw_only.to_payload(), expected);
    }
}
