#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub(crate) enum UvcGet {
    Current = 0x81,
    Minimum = 0x82,
    Maximum = 0x83,
    Resolution = 0x84,
    Default = 0x87,
}
