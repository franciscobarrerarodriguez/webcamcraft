#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Fov {
    Medium,
    Narrow,
    Wide,
}

impl Fov {
    pub(crate) const ALL: [Self; 3] = [Self::Wide, Self::Medium, Self::Narrow];

    pub(crate) fn from_wire(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Wide),
            1 => Some(Self::Medium),
            2 => Some(Self::Narrow),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Medium => "Medium",
            Self::Narrow => "Narrow",
            Self::Wide => "Wide",
        }
    }

    pub(crate) fn wire(self) -> u8 {
        match self {
            Self::Wide => 0,
            Self::Medium => 1,
            Self::Narrow => 2,
        }
    }
}
