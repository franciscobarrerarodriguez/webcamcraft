#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Tab {
    #[default]
    Console,
    Image,
}

impl Tab {
    pub(crate) const ALL: [Self; 2] = [Self::Console, Self::Image];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Console => "Console",
            Self::Image => "Image",
        }
    }
}
