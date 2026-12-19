use std::ffi::{c_char, c_void};
use std::mem::{offset_of, size_of};

pub(super) type CFTypeRef = *const c_void;
pub(super) type CFStringRef = *const c_void;
pub(super) type CFUUIDRef = *const c_void;
pub(super) type IoObjectRef = u32;
pub(super) type KernReturn = i32;
pub(super) type ComSelf = *mut c_void;

pub(super) const KERN_SUCCESS: KernReturn = 0;
pub(super) const IO_MAIN_PORT_DEFAULT: u32 = 0;
pub(super) const CF_NUMBER_SINT32_TYPE: isize = 3;
pub(super) const CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

pub(super) const USB_INTERFACE_USER_CLIENT_TYPE: CFUUIDBytes = CFUUIDBytes([
    0x2d, 0x97, 0x86, 0xc6, 0x9e, 0xf3, 0x11, 0xd4, 0xad, 0x51, 0x00, 0x0a, 0x27, 0x05, 0x28, 0x61,
]);
pub(super) const CF_PLUGIN_INTERFACE: CFUUIDBytes = CFUUIDBytes([
    0xc2, 0x44, 0xe8, 0x58, 0x10, 0x9c, 0x11, 0xd4, 0x91, 0xd4, 0x00, 0x50, 0xe4, 0xc6, 0x42, 0x6f,
]);
pub(super) const USB_INTERFACE_INTERFACE_942: CFUUIDBytes = CFUUIDBytes([
    0x87, 0x52, 0x66, 0x3b, 0xc0, 0x7b, 0x4b, 0xae, 0x95, 0x84, 0x22, 0x03, 0x2f, 0xab, 0x9c, 0x5a,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct CFUUIDBytes(pub(super) [u8; 16]);

#[repr(C)]
pub(super) struct UsbDevRequest {
    pub(super) bm_request_type: u8,
    pub(super) b_request: u8,
    pub(super) w_value: u16,
    pub(super) w_index: u16,
    pub(super) w_length: u16,
    pub(super) p_data: *mut c_void,
    pub(super) w_len_done: u32,
}

#[repr(C)]
pub(super) struct PlugInVtable {
    _reserved: *mut c_void,
    pub(super) query_interface:
        unsafe extern "C" fn(this: ComSelf, iid: CFUUIDBytes, out: *mut *mut c_void) -> i32,
    _add_ref: *const c_void,
    pub(super) release: unsafe extern "C" fn(this: ComSelf) -> u32,
}

#[repr(C)]
pub(super) struct UsbInterfaceVtable {
    _reserved: *mut c_void,
    _query_interface: *const c_void,
    _add_ref: *const c_void,
    pub(super) release: unsafe extern "C" fn(this: ComSelf) -> u32,
    _slots_4_to_16: [*const c_void; 13],
    pub(super) get_interface_number: unsafe extern "C" fn(this: ComSelf, number: *mut u8) -> i32,
    _slots_18_to_23: [*const c_void; 6],
    pub(super) control_request:
        unsafe extern "C" fn(this: ComSelf, pipe: u8, request: *mut UsbDevRequest) -> i32,
    _slots_25_to_55: [*const c_void; 31],
    pub(super) find_next_associated_descriptor: unsafe extern "C" fn(
        this: ComSelf,
        current: *const c_void,
        descriptor_type: u8,
    ) -> *mut c_void,
}

const SLOT: usize = size_of::<*const c_void>();
const _: () = assert!(offset_of!(UsbInterfaceVtable, get_interface_number) == 17 * SLOT);
const _: () = assert!(offset_of!(UsbInterfaceVtable, control_request) == 24 * SLOT);
const _: () = assert!(offset_of!(UsbInterfaceVtable, find_next_associated_descriptor) == 56 * SLOT);
const _: () = assert!(size_of::<UsbDevRequest>() == 24);
const _: () = assert!(offset_of!(UsbDevRequest, p_data) == 8);
const _: () = assert!(offset_of!(UsbDevRequest, w_len_done) == 16);

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    pub(super) fn CFGetTypeID(cf: CFTypeRef) -> usize;
    pub(super) fn CFNumberGetTypeID() -> usize;
    pub(super) fn CFNumberGetValue(number: CFTypeRef, number_type: isize, value: *mut c_void)
    -> u8;
    pub(super) fn CFRelease(cf: CFTypeRef);
    pub(super) fn CFStringCreateWithCString(
        allocator: CFTypeRef,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    pub(super) fn CFUUIDCreateFromUUIDBytes(allocator: CFTypeRef, bytes: CFUUIDBytes) -> CFUUIDRef;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    pub(super) fn IOCreatePlugInInterfaceForService(
        service: IoObjectRef,
        plugin_type: CFUUIDRef,
        interface_type: CFUUIDRef,
        the_interface: *mut *mut *mut PlugInVtable,
        the_score: *mut i32,
    ) -> KernReturn;
    pub(super) fn IOIteratorNext(iterator: IoObjectRef) -> IoObjectRef;
    pub(super) fn IOObjectRelease(object: IoObjectRef) -> KernReturn;
    pub(super) fn IORegistryEntryCreateCFProperty(
        entry: IoObjectRef,
        key: CFStringRef,
        allocator: CFTypeRef,
        options: u32,
    ) -> CFTypeRef;
    pub(super) fn IOServiceGetMatchingServices(
        main_port: u32,
        matching: CFTypeRef,
        existing: *mut IoObjectRef,
    ) -> KernReturn;
    pub(super) fn IOServiceMatching(name: *const c_char) -> CFTypeRef;
}
