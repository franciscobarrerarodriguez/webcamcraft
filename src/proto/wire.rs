pub(crate) const OBSBOT_VENDOR_ID: u16 = 0x3564;
pub(crate) const TINY_2_PRODUCT_ID: u16 = 0xFEF8;

pub(crate) const VIDEO_CLASS: u8 = 0x0E;
pub(crate) const VIDEO_CONTROL_SUBCLASS: u8 = 0x01;

pub(crate) const EXTENSION_UNIT_GUID: [u8; 16] = [
    0x91, 0x72, 0x1E, 0x9A, 0x43, 0x68, 0x83, 0x46, 0x6D, 0x92, 0x39, 0xBC, 0x79, 0x06, 0xEE, 0x49,
];

pub(crate) const FALLBACK_CAMERA_TERMINAL_ID: u8 = 1;
pub(crate) const FALLBACK_EXTENSION_UNIT_ID: u8 = 2;

pub(crate) const EXTENSION_UNIT_PAYLOAD_LENGTH: usize = 60;
pub(crate) const EXTENSION_UNIT_SELECTOR_DIRECT: u8 = 6;
pub(crate) const EXTENSION_UNIT_SELECTOR_REMO: u8 = 2;

pub(crate) const CT_AE_MODE: u8 = 0x02;
pub(crate) const CT_EXPOSURE_TIME_ABSOLUTE: u8 = 0x04;
pub(crate) const CT_FOCUS_ABSOLUTE: u8 = 0x06;
pub(crate) const CT_FOCUS_AUTO: u8 = 0x08;
pub(crate) const CT_ZOOM_ABSOLUTE: u8 = 0x0B;

pub(crate) const PU_BACKLIGHT_COMPENSATION: u8 = 0x01;
pub(crate) const PU_BRIGHTNESS: u8 = 0x02;
pub(crate) const PU_CONTRAST: u8 = 0x03;
pub(crate) const PU_GAIN: u8 = 0x04;
pub(crate) const PU_POWER_LINE_FREQUENCY: u8 = 0x05;
pub(crate) const PU_HUE: u8 = 0x06;
pub(crate) const PU_SATURATION: u8 = 0x07;
pub(crate) const PU_SHARPNESS: u8 = 0x08;
pub(crate) const PU_GAMMA: u8 = 0x09;
pub(crate) const PU_WHITE_BALANCE_TEMPERATURE: u8 = 0x0A;
pub(crate) const PU_WHITE_BALANCE_TEMPERATURE_AUTO: u8 = 0x0B;

pub(crate) const ZOOM_MAX: u16 = 100;

pub(crate) const DIRECT_SET_AI_MODE: u8 = 0x16;
pub(crate) const DIRECT_SET_FACE_EXPOSURE: u8 = 0x03;
pub(crate) const DIRECT_SET_FOV: u8 = 0x04;
pub(crate) const DIRECT_SET_HDR: u8 = 0x01;

pub(crate) const REMO_ADDRESS_AI: u8 = 0x04;
pub(crate) const REMO_ADDRESS_CAMERA: u8 = 0x02;
pub(crate) const REMO_ADDRESS_HOST: u8 = 0x0A;
pub(crate) const REMO_ADDRESS_SYSTEM: u8 = 0x0D;

pub(crate) const REMO_DEVICE_INFO: u16 = 0x1808;
pub(crate) const REMO_FACE_EXPOSURE_READ: u16 = 0x2242;
pub(crate) const REMO_FIRMWARE_VERSION: u16 = 0x0408;
pub(crate) const REMO_GIMBAL_ANGLE: u16 = 0x6444;
pub(crate) const REMO_GIMBAL_SPEED: u16 = 0x6484;
pub(crate) const REMO_GIMBAL_STATE: u16 = 0x6604;
pub(crate) const REMO_GIMBAL_STOP: u16 = 0x6704;
pub(crate) const REMO_MIRROR: u16 = 0x1842;
pub(crate) const REMO_MIRROR_READ: u16 = 0x1802;
pub(crate) const REMO_RUN_STATUS: u16 = 0xA0C2;
pub(crate) const REMO_TRACK_SPEED: u16 = 0x0944;
pub(crate) const REMO_ZONE_TRACKING: u16 = 0x5084;
