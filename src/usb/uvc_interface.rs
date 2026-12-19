use std::ffi::c_void;
use std::ptr;

use super::cf_object::CfObject;
use super::control_address::ControlAddress;
use super::control_transport::ControlTransport;
use super::ffi::{
    CF_PLUGIN_INTERFACE, ComSelf, IO_MAIN_PORT_DEFAULT, IOCreatePlugInInterfaceForService,
    IOServiceGetMatchingServices, IOServiceMatching, KERN_SUCCESS, PlugInVtable,
    USB_INTERFACE_INTERFACE_942, USB_INTERFACE_USER_CLIENT_TYPE, UsbDevRequest, UsbInterfaceVtable,
};
use super::io_object::IoObject;
use super::usb_error::UsbError;
use crate::proto::UvcGet;
use crate::proto::wire::{VIDEO_CLASS, VIDEO_CONTROL_SUBCLASS};

const CS_INTERFACE: u8 = 0x24;
const MAX_DESCRIPTORS: usize = 64;
const MAX_TRANSFER: usize = 64;
const REQUEST_TYPE_CLASS_INTERFACE_IN: u8 = 0xA1;
const REQUEST_TYPE_CLASS_INTERFACE_OUT: u8 = 0x21;
const SET_CUR: u8 = 0x01;
const IO_RETURN_ERROR: i32 = 0xE000_02BC_u32.cast_signed();

pub(crate) struct UvcInterface {
    handle: *mut *const UsbInterfaceVtable,
    number: u8,
    product_id: u16,
}

impl UvcInterface {
    fn com_self(&self) -> ComSelf {
        self.handle.cast()
    }

    fn control(
        &self,
        operation: &'static str,
        transfer: &mut UsbDevRequest,
    ) -> Result<usize, UsbError> {
        // SAFETY: `handle` is a live interface; `transfer.p_data` points at a buffer of at
        // least `w_length` bytes that outlives this synchronous call.
        let status = unsafe { ((**self.handle).control_request)(self.com_self(), 0, transfer) };
        if status != KERN_SUCCESS {
            return Err(UsbError::new(operation, status));
        }
        Ok(usize::try_from(transfer.w_len_done).unwrap_or(0))
    }

    fn from_service(product_id: u16, service: &IoObject) -> Result<Self, UsbError> {
        let (Some(plugin_type), Some(plugin_interface)) = (
            CfObject::uuid(USB_INTERFACE_USER_CLIENT_TYPE),
            CfObject::uuid(CF_PLUGIN_INTERFACE),
        ) else {
            return Err(UsbError::new("CFUUIDCreateFromUUIDBytes", IO_RETURN_ERROR));
        };
        let mut plugin: *mut *mut PlugInVtable = ptr::null_mut();
        let mut score = 0;
        // SAFETY: `service` is live, both UUIDs are live CFUUIDs, out-slots are valid.
        let status = unsafe {
            IOCreatePlugInInterfaceForService(
                service.as_raw(),
                plugin_type.as_raw(),
                plugin_interface.as_raw(),
                &raw mut plugin,
                &raw mut score,
            )
        };
        if status != KERN_SUCCESS {
            return Err(UsbError::new("IOCreatePlugInInterfaceForService", status));
        }
        if plugin.is_null() {
            return Err(UsbError::new(
                "IOCreatePlugInInterfaceForService",
                IO_RETURN_ERROR,
            ));
        }
        let plugin = PlugIn(plugin);
        let mut interface: *mut c_void = ptr::null_mut();
        // SAFETY: `plugin` is a live IOCFPlugInInterface; the IID is passed by value as
        // COM requires and `interface` is a valid out-slot.
        let result = unsafe {
            ((**plugin.0).query_interface)(
                plugin.0.cast(),
                USB_INTERFACE_INTERFACE_942,
                &raw mut interface,
            )
        };
        if result != 0 || interface.is_null() {
            return Err(UsbError::new("QueryInterface", result));
        }
        let mut uvc = Self {
            handle: interface.cast(),
            number: 0,
            product_id,
        };
        let mut number = 0u8;
        // SAFETY: `handle` was just returned by QueryInterface for this vtable layout.
        let status =
            unsafe { ((**uvc.handle).get_interface_number)(uvc.com_self(), &raw mut number) };
        if status != KERN_SUCCESS {
            return Err(UsbError::new("GetInterfaceNumber", status));
        }
        uvc.number = number;
        Ok(uvc)
    }

    pub(crate) fn open_first(vendor_id: u16) -> Result<Option<Self>, UsbError> {
        // SAFETY: the class name is a valid NUL-terminated string literal.
        let matching = unsafe { IOServiceMatching(c"IOUSBHostInterface".as_ptr()) };
        if matching.is_null() {
            return Err(UsbError::new("IOServiceMatching", IO_RETURN_ERROR));
        }
        let mut raw_iterator = 0;
        // SAFETY: `matching` is a fresh dictionary whose reference this call consumes;
        // `raw_iterator` is a valid out-slot.
        let status = unsafe {
            IOServiceGetMatchingServices(IO_MAIN_PORT_DEFAULT, matching, &raw mut raw_iterator)
        };
        if status != KERN_SUCCESS {
            return Err(UsbError::new("IOServiceGetMatchingServices", status));
        }
        let Some(iterator) = IoObject::from_raw(raw_iterator) else {
            return Ok(None);
        };
        while let Some(service) = iterator.next() {
            let matches = service.integer_property(c"idVendor") == Some(i32::from(vendor_id))
                && service.integer_property(c"bInterfaceClass") == Some(i32::from(VIDEO_CLASS))
                && service.integer_property(c"bInterfaceSubClass")
                    == Some(i32::from(VIDEO_CONTROL_SUBCLASS));
            if matches {
                let product_id = service
                    .integer_property(c"idProduct")
                    .and_then(|id| u16::try_from(id).ok())
                    .unwrap_or_default();
                return Self::from_service(product_id, &service).map(Some);
            }
        }
        Ok(None)
    }

    fn request(&self, address: ControlAddress, request: u8, request_type: u8) -> UsbDevRequest {
        UsbDevRequest {
            bm_request_type: request_type,
            b_request: request,
            w_value: u16::from(address.selector) << 8,
            w_index: (u16::from(address.unit) << 8) | u16::from(self.number),
            w_length: 0,
            p_data: ptr::null_mut(),
            w_len_done: 0,
        }
    }
}

impl ControlTransport for UvcInterface {
    fn class_descriptors(&self) -> Vec<Vec<u8>> {
        let mut found = Vec::new();
        let mut current: *const c_void = ptr::null();
        for _ in 0..MAX_DESCRIPTORS {
            // SAFETY: `handle` is a live interface; `current` is null or a pointer this
            // same call returned, which stays valid while the interface is alive.
            let next = unsafe {
                ((**self.handle).find_next_associated_descriptor)(
                    self.com_self(),
                    current,
                    CS_INTERFACE,
                )
            };
            if next.is_null() {
                break;
            }
            // SAFETY: IOKit returns a pointer to a descriptor whose first byte is its length.
            let length = usize::from(unsafe { *next.cast::<u8>() });
            if length < 3 {
                break;
            }
            // SAFETY: the descriptor spans `length` readable bytes, per its own header.
            let bytes = unsafe { std::slice::from_raw_parts(next.cast::<u8>(), length) };
            found.push(bytes.to_vec());
            current = next;
        }
        found
    }

    fn get(
        &self,
        address: ControlAddress,
        buffer: &mut [u8],
        request: UvcGet,
    ) -> Result<usize, UsbError> {
        let length = u16::try_from(buffer.len().min(MAX_TRANSFER)).unwrap_or(0);
        let mut transfer = self.request(address, request as u8, REQUEST_TYPE_CLASS_INTERFACE_IN);
        transfer.w_length = length;
        transfer.p_data = buffer.as_mut_ptr().cast();
        self.control("GET", &mut transfer)
    }

    fn product_id(&self) -> u16 {
        self.product_id
    }

    fn set(&self, address: ControlAddress, data: &[u8]) -> Result<(), UsbError> {
        let mut staging = [0u8; MAX_TRANSFER];
        let length = data.len().min(MAX_TRANSFER);
        staging[..length].copy_from_slice(&data[..length]);
        let mut transfer = self.request(address, SET_CUR, REQUEST_TYPE_CLASS_INTERFACE_OUT);
        transfer.w_length = u16::try_from(length).unwrap_or(0);
        transfer.p_data = staging.as_mut_ptr().cast();
        self.control("SET_CUR", &mut transfer).map(|_| ())
    }
}

impl Drop for UvcInterface {
    fn drop(&mut self) {
        // SAFETY: `handle` came from QueryInterface, which added the reference released here.
        unsafe { ((**self.handle).release)(self.com_self()) };
    }
}

struct PlugIn(*mut *mut PlugInVtable);

impl Drop for PlugIn {
    fn drop(&mut self) {
        // SAFETY: the plug-in was created with one reference, released exactly once here.
        unsafe { ((**self.0).release)(self.0.cast()) };
    }
}
