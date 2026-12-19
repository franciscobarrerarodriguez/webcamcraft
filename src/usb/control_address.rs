#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ControlAddress {
    pub(crate) selector: u8,
    pub(crate) unit: u8,
}
