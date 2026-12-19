use crate::proto::ImageControl;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ImageControlState {
    pub(crate) control: ImageControl,
    pub(crate) default: i32,
    pub(crate) max: i32,
    pub(crate) min: i32,
    pub(crate) step: i32,
    pub(crate) value: i32,
}
