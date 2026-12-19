#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RunState {
    Asleep,
    Awake,
}

impl RunState {
    pub(crate) fn from_wire(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Awake),
            3 => Some(Self::Asleep),
            _ => None,
        }
    }

    pub(crate) fn request_payload(self) -> Vec<u8> {
        let value: u32 = match self {
            Self::Awake => 0,
            Self::Asleep => 1,
        };
        value.to_le_bytes().to_vec()
    }
}
