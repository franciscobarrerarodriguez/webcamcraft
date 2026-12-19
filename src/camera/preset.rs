use crate::proto::GimbalAngles;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Preset {
    pub(crate) angles: GimbalAngles,
    pub(crate) zoom: u16,
}
