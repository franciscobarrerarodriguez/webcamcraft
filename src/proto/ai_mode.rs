use super::human_framing::HumanFraming;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AiMode {
    Desk,
    Group,
    Hand,
    Human(HumanFraming),
    Off,
    Whiteboard,
}

impl AiMode {
    pub(crate) const SCENES: [Self; 4] = [Self::Desk, Self::Whiteboard, Self::Hand, Self::Group];

    pub(crate) fn from_wire(work: u8, sub: u8) -> Option<Self> {
        match work {
            0 => Some(Self::Off),
            1 => Some(Self::Group),
            2 => HumanFraming::from_wire(sub).map(Self::Human),
            3 => Some(Self::Hand),
            4 => Some(Self::Whiteboard),
            5 => Some(Self::Desk),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Desk => "Desk",
            Self::Group => "Group",
            Self::Hand => "Hand tracking",
            Self::Human(framing) => framing.label(),
            Self::Off => "Off",
            Self::Whiteboard => "Whiteboard",
        }
    }

    pub(crate) fn wire(self) -> (u8, u8) {
        match self {
            Self::Off => (0, 0),
            Self::Group => (1, 0),
            Self::Human(framing) => (2, framing.wire()),
            Self::Hand => (3, 0),
            Self::Whiteboard => (4, 0),
            Self::Desk => (5, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AiMode, HumanFraming};

    #[test]
    fn round_trips_every_mode_through_the_wire_value() {
        let modes = AiMode::SCENES
            .into_iter()
            .chain([AiMode::Off])
            .chain(HumanFraming::ALL.map(AiMode::Human));
        for mode in modes {
            let (work, sub) = mode.wire();
            assert_eq!(AiMode::from_wire(work, sub), Some(mode));
        }
    }

    #[test]
    fn reports_the_switching_state_as_unknown() {
        assert_eq!(AiMode::from_wire(6, 0), None);
    }
}
