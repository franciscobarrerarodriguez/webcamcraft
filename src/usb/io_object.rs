use std::ffi::CStr;
use std::ptr;

use super::cf_object::CfObject;
use super::ffi::{IOIteratorNext, IOObjectRelease, IORegistryEntryCreateCFProperty, IoObjectRef};

pub(super) struct IoObject(IoObjectRef);

impl IoObject {
    pub(super) fn as_raw(&self) -> IoObjectRef {
        self.0
    }

    pub(super) fn from_raw(raw: IoObjectRef) -> Option<Self> {
        (raw != 0).then_some(Self(raw))
    }

    pub(super) fn integer_property(&self, key: &CStr) -> Option<i32> {
        let key = CfObject::string(key)?;
        // SAFETY: `self.0` is a live registry entry and `key` a live CFString.
        let raw = unsafe { IORegistryEntryCreateCFProperty(self.0, key.as_raw(), ptr::null(), 0) };
        CfObject::from_create(raw)?.to_i32()
    }

    pub(super) fn next(&self) -> Option<Self> {
        // SAFETY: `self.0` is a live iterator owned by `self`.
        Self::from_raw(unsafe { IOIteratorNext(self.0) })
    }
}

impl Drop for IoObject {
    fn drop(&mut self) {
        // SAFETY: `self.0` is non-zero and owned only by this wrapper.
        unsafe { IOObjectRelease(self.0) };
    }
}
