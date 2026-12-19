use super::unit_kind::UnitKind;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ControlWrite {
    pub(crate) data: Vec<u8>,
    pub(crate) selector: u8,
    pub(crate) unit: UnitKind,
}
