use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProtoError {
    BadChecksum,
    BadMagic,
    PayloadTooLong,
    Truncated,
    UnexpectedReply,
}

impl fmt::Display for ProtoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadChecksum => "frame checksum mismatch",
            Self::BadMagic => "not a Remo frame",
            Self::PayloadTooLong => "payload does not fit in one frame",
            Self::Truncated => "reply shorter than expected",
            Self::UnexpectedReply => "reply does not match the request",
        })
    }
}

impl std::error::Error for ProtoError {}
