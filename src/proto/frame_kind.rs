#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FrameKind {
    Query,
    Response,
    Write,
}

impl FrameKind {
    pub(crate) fn from_wire(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Query),
            1 => Some(Self::Write),
            2 => Some(Self::Response),
            _ => None,
        }
    }

    pub(crate) fn wire(self) -> u8 {
        match self {
            Self::Query => 0,
            Self::Write => 1,
            Self::Response => 2,
        }
    }
}
