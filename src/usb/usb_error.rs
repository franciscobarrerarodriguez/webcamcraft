use std::fmt;

use super::ffi::KernReturn;

const GONE: [u32; 4] = [0xE000_02C0, 0xE000_02D9, 0xE000_02ED, 0xE000_02EB];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct UsbError {
    code: KernReturn,
    operation: &'static str,
}

impl UsbError {
    pub(crate) fn is_disconnect(self) -> bool {
        GONE.contains(&self.code.cast_unsigned())
    }

    pub(super) fn new(operation: &'static str, code: KernReturn) -> Self {
        Self { code, operation }
    }
}

impl fmt::Display for UsbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} failed (0x{:08x})",
            self.operation,
            self.code.cast_unsigned()
        )
    }
}

impl std::error::Error for UsbError {}
