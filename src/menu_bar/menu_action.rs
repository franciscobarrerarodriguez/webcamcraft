use crate::proto::AiMode;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MenuAction {
    AiMode(AiMode),
    OpenWindow,
    Preset(usize),
    Quit,
    ResetView,
    StartAtLogin,
    ToggleSleep,
}
