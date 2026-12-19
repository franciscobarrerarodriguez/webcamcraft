use super::control_style::ControlStyle;
use super::unit_kind::UnitKind;
use super::wire::{
    CT_AE_MODE, CT_EXPOSURE_TIME_ABSOLUTE, CT_FOCUS_ABSOLUTE, CT_FOCUS_AUTO,
    PU_BACKLIGHT_COMPENSATION, PU_BRIGHTNESS, PU_CONTRAST, PU_GAIN, PU_GAMMA, PU_HUE,
    PU_POWER_LINE_FREQUENCY, PU_SATURATION, PU_SHARPNESS, PU_WHITE_BALANCE_TEMPERATURE,
    PU_WHITE_BALANCE_TEMPERATURE_AUTO,
};

const AE_MANUAL: i32 = 1;
const AE_AUTO: i32 = 2;
const AE_APERTURE_PRIORITY: i32 = 8;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum ImageControl {
    AutoExposure,
    AutoFocus,
    AutoWhiteBalance,
    BacklightCompensation,
    Brightness,
    Contrast,
    Exposure,
    Focus,
    Gain,
    Gamma,
    Hue,
    PowerLineFrequency,
    Saturation,
    Sharpness,
    WhiteBalance,
}

impl ImageControl {
    pub(crate) const ALL: [Self; 15] = [
        Self::AutoExposure,
        Self::Exposure,
        Self::Gain,
        Self::AutoWhiteBalance,
        Self::WhiteBalance,
        Self::AutoFocus,
        Self::Focus,
        Self::Brightness,
        Self::Contrast,
        Self::Saturation,
        Self::Sharpness,
        Self::Hue,
        Self::Gamma,
        Self::BacklightCompensation,
        Self::PowerLineFrequency,
    ];

    pub(crate) fn auto_partner(self) -> Option<Self> {
        match self {
            Self::Exposure => Some(Self::AutoExposure),
            Self::Focus => Some(Self::AutoFocus),
            Self::WhiteBalance => Some(Self::AutoWhiteBalance),
            _ => None,
        }
    }

    pub(crate) fn decode(self, raw: &[u8]) -> Option<i32> {
        let bytes = raw.get(..self.size())?;
        Some(match (bytes, self.signed()) {
            ([byte], _) => i32::from(*byte),
            ([low, high], true) => i32::from(i16::from_le_bytes([*low, *high])),
            ([low, high], false) => i32::from(u16::from_le_bytes([*low, *high])),
            ([first, second, third, fourth], _) => {
                i32::try_from(u32::from_le_bytes([*first, *second, *third, *fourth]))
                    .unwrap_or(i32::MAX)
            }
            _ => return None,
        })
    }

    pub(crate) fn encode(self, value: i32) -> Vec<u8> {
        let mut bytes = value.to_le_bytes().to_vec();
        bytes.truncate(self.size());
        bytes
    }

    pub(crate) fn is_on(self, value: i32) -> bool {
        match self {
            Self::AutoExposure => value != AE_MANUAL,
            _ => value != 0,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::AutoExposure => "Auto exposure",
            Self::AutoFocus => "Auto focus",
            Self::AutoWhiteBalance => "Auto white balance",
            Self::BacklightCompensation => "Backlight compensation",
            Self::Brightness => "Brightness",
            Self::Contrast => "Contrast",
            Self::Exposure => "Exposure",
            Self::Focus => "Focus",
            Self::Gain => "Gain",
            Self::Gamma => "Gamma",
            Self::Hue => "Hue",
            Self::PowerLineFrequency => "Anti-flicker",
            Self::Saturation => "Saturation",
            Self::Sharpness => "Sharpness",
            Self::WhiteBalance => "White balance",
        }
    }

    pub(crate) fn selector(self) -> u8 {
        match self {
            Self::AutoExposure => CT_AE_MODE,
            Self::AutoFocus => CT_FOCUS_AUTO,
            Self::AutoWhiteBalance => PU_WHITE_BALANCE_TEMPERATURE_AUTO,
            Self::BacklightCompensation => PU_BACKLIGHT_COMPENSATION,
            Self::Brightness => PU_BRIGHTNESS,
            Self::Contrast => PU_CONTRAST,
            Self::Exposure => CT_EXPOSURE_TIME_ABSOLUTE,
            Self::Focus => CT_FOCUS_ABSOLUTE,
            Self::Gain => PU_GAIN,
            Self::Gamma => PU_GAMMA,
            Self::Hue => PU_HUE,
            Self::PowerLineFrequency => PU_POWER_LINE_FREQUENCY,
            Self::Saturation => PU_SATURATION,
            Self::Sharpness => PU_SHARPNESS,
            Self::WhiteBalance => PU_WHITE_BALANCE_TEMPERATURE,
        }
    }

    fn signed(self) -> bool {
        matches!(self, Self::Brightness | Self::Hue)
    }

    pub(crate) fn size(self) -> usize {
        match self {
            Self::AutoExposure
            | Self::AutoFocus
            | Self::AutoWhiteBalance
            | Self::PowerLineFrequency => 1,
            Self::Exposure => 4,
            _ => 2,
        }
    }

    pub(crate) fn style(self) -> ControlStyle {
        match self {
            Self::AutoExposure | Self::AutoFocus | Self::AutoWhiteBalance => ControlStyle::Toggle,
            Self::PowerLineFrequency => {
                ControlStyle::Choice(&[(0, "Off"), (1, "50 Hz"), (2, "60 Hz"), (3, "Auto")])
            }
            _ => ControlStyle::Slider,
        }
    }

    pub(crate) fn support_bit(self) -> u32 {
        match self {
            Self::Brightness => 0,
            Self::AutoExposure | Self::Contrast => 1,
            Self::Hue => 2,
            Self::Exposure | Self::Saturation => 3,
            Self::Sharpness => 4,
            Self::Focus | Self::Gamma => 5,
            Self::WhiteBalance => 6,
            Self::BacklightCompensation => 8,
            Self::Gain => 9,
            Self::PowerLineFrequency => 10,
            Self::AutoWhiteBalance => 12,
            Self::AutoFocus => 17,
        }
    }

    pub(crate) fn switch_value(self, enabled: bool, supported: i32) -> i32 {
        match (self, enabled) {
            (Self::AutoExposure, false) => AE_MANUAL,
            (Self::AutoExposure, true) if supported & AE_APERTURE_PRIORITY != 0 => {
                AE_APERTURE_PRIORITY
            }
            (Self::AutoExposure, true) => AE_AUTO,
            (_, enabled) => i32::from(enabled),
        }
    }

    pub(crate) fn unit(self) -> UnitKind {
        match self {
            Self::AutoExposure | Self::AutoFocus | Self::Exposure | Self::Focus => {
                UnitKind::CameraTerminal
            }
            _ => UnitKind::Processing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ImageControl;

    #[test]
    fn decodes_signed_brightness() {
        assert_eq!(ImageControl::Brightness.decode(&[0xF6, 0xFF]), Some(-10));
    }

    #[test]
    fn decodes_unsigned_white_balance_above_i16() {
        assert_eq!(
            ImageControl::WhiteBalance.decode(&[0x40, 0x9C]),
            Some(40_000)
        );
    }

    #[test]
    fn decodes_four_byte_exposure() {
        assert_eq!(
            ImageControl::Exposure.decode(&[0x10, 0x27, 0, 0]),
            Some(10_000)
        );
    }

    #[test]
    fn refuses_a_short_reply() {
        assert_eq!(ImageControl::Exposure.decode(&[0x10, 0x27]), None);
    }

    #[test]
    fn encodes_to_the_control_width() {
        assert_eq!(ImageControl::Brightness.encode(-10), vec![0xF6, 0xFF]);
        assert_eq!(ImageControl::AutoFocus.encode(1), vec![1]);
        assert_eq!(ImageControl::Exposure.encode(156), vec![156, 0, 0, 0]);
    }

    #[test]
    fn prefers_aperture_priority_for_auto_exposure_when_offered() {
        let control = ImageControl::AutoExposure;
        assert_eq!(control.switch_value(true, 0b1001), 8);
        assert_eq!(control.switch_value(true, 0b0011), 2);
        assert_eq!(control.switch_value(false, 0b1001), 1);
        assert!(control.is_on(8));
        assert!(!control.is_on(1));
    }
}
