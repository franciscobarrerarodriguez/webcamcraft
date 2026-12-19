#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HumanFraming {
    CloseUp,
    Headless,
    LowerBody,
    Normal,
    UpperBody,
}

impl HumanFraming {
    pub(crate) const ALL: [Self; 5] = [
        Self::Normal,
        Self::UpperBody,
        Self::CloseUp,
        Self::Headless,
        Self::LowerBody,
    ];

    pub(crate) fn from_wire(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Normal),
            1 => Some(Self::UpperBody),
            2 => Some(Self::CloseUp),
            3 => Some(Self::Headless),
            4 => Some(Self::LowerBody),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::CloseUp => "Close-up",
            Self::Headless => "Headless",
            Self::LowerBody => "Lower body",
            Self::Normal => "Normal",
            Self::UpperBody => "Upper body",
        }
    }

    pub(crate) fn wire(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::UpperBody => 1,
            Self::CloseUp => 2,
            Self::Headless => 3,
            Self::LowerBody => 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HumanFraming;

    #[test]
    fn round_trips_every_framing_through_the_wire_value() {
        for framing in HumanFraming::ALL {
            assert_eq!(HumanFraming::from_wire(framing.wire()), Some(framing));
        }
    }

    #[test]
    fn rejects_unknown_sub_modes() {
        assert_eq!(HumanFraming::from_wire(5), None);
    }
}
