use std::fmt;

use super::proto_error::ProtoError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FirmwareVersion {
    pub(crate) build: u8,
    pub(crate) major: u8,
    pub(crate) minor: u8,
    pub(crate) patch: u8,
}

impl FirmwareVersion {
    pub(crate) fn from_reply(payload: &[u8]) -> Result<Self, ProtoError> {
        match payload {
            [build, patch, minor, major, ..] => Ok(Self {
                build: *build,
                major: *major,
                minor: *minor,
                patch: *patch,
            }),
            _ => Err(ProtoError::Truncated),
        }
    }
}

impl fmt::Display for FirmwareVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}.{}.{}.{}",
            self.major, self.minor, self.patch, self.build
        )
    }
}

#[cfg(test)]
mod tests {
    use super::FirmwareVersion;
    use crate::proto::proto_error::ProtoError;
    use crate::proto::remo_frame::RemoFrame;
    use crate::proto::wire::REMO_FIRMWARE_VERSION;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|index| {
                u8::from_str_radix(&text[index..index + 2], 16).expect("test vectors are valid hex")
            })
            .collect()
    }

    #[test]
    fn reads_the_version_the_sdk_logged_from_a_captured_reply() {
        let raw = hex(concat!(
            "aa2901000c00f0450d0a08040800f6510b04000600000000000000000000",
            "000000000000000000000000000000000000000000000000000000000000"
        ));
        let reply = RemoFrame::decode(&raw).expect("captured frame is valid");
        assert_eq!(reply.command, REMO_FIRMWARE_VERSION);
        let version = FirmwareVersion::from_reply(&reply.payload).expect("payload has a version");
        assert_eq!(version.to_string(), "6.0.4.11");
    }

    #[test]
    fn rejects_a_short_reply() {
        assert_eq!(
            FirmwareVersion::from_reply(&[11, 4, 0]),
            Err(ProtoError::Truncated)
        );
    }
}
