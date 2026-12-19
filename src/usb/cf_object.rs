use std::ffi::{CStr, c_void};
use std::ptr;

use super::ffi::{
    CF_NUMBER_SINT32_TYPE, CF_STRING_ENCODING_UTF8, CFGetTypeID, CFNumberGetTypeID,
    CFNumberGetValue, CFRelease, CFStringCreateWithCString, CFTypeRef, CFUUIDBytes,
    CFUUIDCreateFromUUIDBytes,
};

pub(super) struct CfObject(CFTypeRef);

impl CfObject {
    pub(super) fn as_raw(&self) -> CFTypeRef {
        self.0
    }

    pub(super) fn from_create(raw: CFTypeRef) -> Option<Self> {
        (!raw.is_null()).then_some(Self(raw))
    }

    pub(super) fn string(text: &CStr) -> Option<Self> {
        // SAFETY: `text` is a valid NUL-terminated string for the duration of the call.
        let raw = unsafe {
            CFStringCreateWithCString(ptr::null(), text.as_ptr(), CF_STRING_ENCODING_UTF8)
        };
        Self::from_create(raw)
    }

    pub(super) fn to_i32(&self) -> Option<i32> {
        // SAFETY: `self.0` is a live CF object owned by `self`.
        let is_number = unsafe { CFGetTypeID(self.0) == CFNumberGetTypeID() };
        if !is_number {
            return None;
        }
        let mut value: i32 = 0;
        // SAFETY: `self.0` is a CFNumber (checked above) and `value` is a valid i32 out-slot.
        let converted = unsafe {
            CFNumberGetValue(
                self.0,
                CF_NUMBER_SINT32_TYPE,
                ptr::from_mut(&mut value).cast::<c_void>(),
            )
        };
        (converted != 0).then_some(value)
    }

    pub(super) fn uuid(bytes: CFUUIDBytes) -> Option<Self> {
        // SAFETY: plain value arguments; the default allocator is requested with null.
        let raw = unsafe { CFUUIDCreateFromUUIDBytes(ptr::null(), bytes) };
        Self::from_create(raw)
    }
}

impl Drop for CfObject {
    fn drop(&mut self) {
        // SAFETY: `self.0` is non-null and this wrapper holds the only owning reference.
        unsafe { CFRelease(self.0) };
    }
}
