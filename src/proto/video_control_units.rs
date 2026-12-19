use super::image_control::ImageControl;
use super::unit_info::UnitInfo;
use super::unit_kind::UnitKind;
use super::wire::{EXTENSION_UNIT_GUID, FALLBACK_CAMERA_TERMINAL_ID, FALLBACK_EXTENSION_UNIT_ID};

const CS_INTERFACE: u8 = 0x24;
const VC_INPUT_TERMINAL: u8 = 0x02;
const VC_PROCESSING_UNIT: u8 = 0x05;
const VC_EXTENSION_UNIT: u8 = 0x06;
const ITT_CAMERA: u16 = 0x0201;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct VideoControlUnits {
    pub(crate) camera_terminal: Option<UnitInfo>,
    pub(crate) extension: Option<u8>,
    pub(crate) processing: Option<UnitInfo>,
}

impl VideoControlUnits {
    pub(crate) fn id(&self, unit: UnitKind) -> Option<u8> {
        match unit {
            UnitKind::CameraTerminal => Some(
                self.camera_terminal
                    .map_or(FALLBACK_CAMERA_TERMINAL_ID, |info| info.id),
            ),
            UnitKind::Extension => Some(self.extension.unwrap_or(FALLBACK_EXTENSION_UNIT_ID)),
            UnitKind::Processing => self.processing.map(|info| info.id),
        }
    }

    pub(crate) fn parse<'a>(descriptors: impl IntoIterator<Item = &'a [u8]>) -> Self {
        let mut units = Self::default();
        for descriptor in descriptors {
            let [length, CS_INTERFACE, subtype, id, ..] = *descriptor else {
                continue;
            };
            if usize::from(length) != descriptor.len() {
                continue;
            }
            match subtype {
                VC_INPUT_TERMINAL if terminal_type(descriptor) == Some(ITT_CAMERA) => {
                    units.camera_terminal = Some(UnitInfo {
                        controls: bitmap(descriptor, 14),
                        id,
                    });
                }
                VC_PROCESSING_UNIT => {
                    units.processing = Some(UnitInfo {
                        controls: bitmap(descriptor, 7),
                        id,
                    });
                }
                VC_EXTENSION_UNIT if descriptor.get(4..20) == Some(&EXTENSION_UNIT_GUID[..]) => {
                    units.extension = Some(id);
                }
                _ => {}
            }
        }
        units
    }

    pub(crate) fn supports(&self, control: ImageControl) -> bool {
        let info = match control.unit() {
            UnitKind::CameraTerminal => self.camera_terminal,
            UnitKind::Processing => self.processing,
            UnitKind::Extension => None,
        };
        info.is_some_and(|info| info.controls & (1 << control.support_bit()) != 0)
    }
}

fn terminal_type(descriptor: &[u8]) -> Option<u16> {
    let bytes = descriptor.get(4..6)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn bitmap(descriptor: &[u8], size_at: usize) -> u32 {
    let Some(&size) = descriptor.get(size_at) else {
        return 0;
    };
    let start = size_at + 1;
    let end = (start + usize::from(size))
        .min(descriptor.len())
        .min(start + 4);
    descriptor
        .get(start..end)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .fold(0, |bitmap, (index, &byte)| {
            bitmap | (u32::from(byte) << (8 * index))
        })
}

#[cfg(test)]
mod tests {
    use super::{UnitInfo, VideoControlUnits};
    use crate::proto::image_control::ImageControl;
    use crate::proto::unit_kind::UnitKind;
    use crate::proto::wire::EXTENSION_UNIT_GUID;

    fn camera_terminal() -> Vec<u8> {
        vec![
            18, 0x24, 0x02, 1, 0x01, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0x0A, 0x02, 0x02,
        ]
    }

    fn processing_unit() -> Vec<u8> {
        vec![13, 0x24, 0x05, 3, 1, 0, 0, 3, 0x0B, 0x10, 0x00, 0, 0]
    }

    fn extension_unit(guid: [u8; 16]) -> Vec<u8> {
        let mut descriptor = vec![27, 0x24, 0x06, 2];
        descriptor.extend_from_slice(&guid);
        descriptor.extend_from_slice(&[2, 1, 1, 1, 0x03, 0]);
        descriptor.push(0);
        descriptor
    }

    #[test]
    fn finds_every_unit_and_its_controls() {
        let descriptors = [
            camera_terminal(),
            processing_unit(),
            extension_unit(EXTENSION_UNIT_GUID),
        ];
        let units = VideoControlUnits::parse(descriptors.iter().map(Vec::as_slice));
        assert_eq!(
            units.camera_terminal,
            Some(UnitInfo {
                controls: 0x02_020A,
                id: 1
            })
        );
        assert_eq!(
            units.processing,
            Some(UnitInfo {
                controls: 0x10_0B,
                id: 3
            })
        );
        assert_eq!(units.extension, Some(2));
        assert!(units.supports(ImageControl::Brightness));
        assert!(units.supports(ImageControl::AutoWhiteBalance));
        assert!(units.supports(ImageControl::AutoFocus));
        assert!(!units.supports(ImageControl::Hue));
        assert!(!units.supports(ImageControl::Focus));
    }

    #[test]
    fn ignores_an_extension_unit_from_another_vendor() {
        let foreign = extension_unit([0x11; 16]);
        let units = VideoControlUnits::parse([foreign.as_slice()]);
        assert_eq!(units.extension, None);
        assert_eq!(units.id(UnitKind::Extension), Some(2));
    }

    #[test]
    fn skips_descriptors_whose_length_byte_lies() {
        let mut broken = processing_unit();
        broken[0] = 40;
        let units = VideoControlUnits::parse([broken.as_slice()]);
        assert_eq!(units.processing, None);
        assert_eq!(units.id(UnitKind::Processing), None);
    }
}
