#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TrackingSpeed {
    Sport,
    Standard,
}

impl TrackingSpeed {
    pub(crate) const ALL: [Self; 2] = [Self::Standard, Self::Sport];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Sport => "Sport",
            Self::Standard => "Standard",
        }
    }

    pub(crate) fn wire(self) -> u8 {
        match self {
            Self::Standard => 2,
            Self::Sport => 3,
        }
    }
}
