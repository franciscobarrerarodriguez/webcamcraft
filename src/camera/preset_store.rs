use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use super::camera_state::PRESET_SLOTS;
use super::preset::Preset;
use crate::proto::GimbalAngles;

pub(crate) struct PresetStore {
    path: Option<PathBuf>,
    slots: [Option<Preset>; PRESET_SLOTS],
}

impl PresetStore {
    pub(crate) fn get(&self, slot: usize) -> Option<Preset> {
        self.slots.get(slot).copied().flatten()
    }

    #[cfg(test)]
    pub(crate) fn in_memory() -> Self {
        Self {
            path: None,
            slots: [None; PRESET_SLOTS],
        }
    }

    pub(crate) fn load() -> Self {
        let path = std::env::var_os("HOME").map(|home| {
            PathBuf::from(home).join("Library/Application Support/webcamcraft/presets.txt")
        });
        let mut store = Self {
            path,
            slots: [None; PRESET_SLOTS],
        };
        store.reload();
        store
    }

    pub(crate) fn reload(&mut self) {
        self.slots = self
            .path
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
            .map(|text| parse(&text))
            .unwrap_or_default();
    }

    pub(crate) fn set(&mut self, preset: Preset, slot: usize) -> std::io::Result<()> {
        if let Some(entry) = self.slots.get_mut(slot) {
            *entry = Some(preset);
        }
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(directory) = path.parent() {
            fs::create_dir_all(directory)?;
        }
        fs::write(path, serialize(&self.slots))
    }

    pub(crate) fn slots(&self) -> [Option<Preset>; PRESET_SLOTS] {
        self.slots
    }
}

fn parse(text: &str) -> [Option<Preset>; PRESET_SLOTS] {
    let mut slots = [None; PRESET_SLOTS];
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [slot, pitch, roll, yaw, zoom] = fields.as_slice() else {
            continue;
        };
        let parsed = (|| {
            let slot: usize = slot.parse().ok()?;
            let angles = GimbalAngles {
                pitch: pitch.parse().ok()?,
                roll: roll.parse().ok()?,
                yaw: yaw.parse().ok()?,
            };
            Some((
                slot,
                Preset {
                    angles,
                    zoom: zoom.parse().ok()?,
                },
            ))
        })();
        if let Some((slot, preset)) = parsed
            && let Some(entry) = slots.get_mut(slot)
        {
            *entry = Some(preset);
        }
    }
    slots
}

fn serialize(slots: &[Option<Preset>; PRESET_SLOTS]) -> String {
    let mut text = String::new();
    for (slot, preset) in slots.iter().enumerate() {
        if let Some(Preset { angles, zoom }) = preset {
            let _ = writeln!(
                text,
                "{slot} {} {} {} {zoom}",
                angles.pitch, angles.roll, angles.yaw
            );
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{Preset, parse, serialize};
    use crate::proto::GimbalAngles;

    #[test]
    fn round_trips_presets_through_the_file_format() {
        let preset = Preset {
            angles: GimbalAngles {
                pitch: -12.5,
                roll: 0.0,
                yaw: 33.1,
            },
            zoom: 40,
        };
        let slots = [None, Some(preset), None];
        assert_eq!(parse(&serialize(&slots)), slots);
    }

    #[test]
    fn ignores_malformed_and_out_of_range_lines() {
        let slots = parse("garbage\n9 1 2 3 4\n0 1 2 3\n2 1.5 0 -4 100\n");
        assert_eq!(slots[0], None);
        assert_eq!(
            slots[2],
            Some(Preset {
                angles: GimbalAngles {
                    pitch: 1.5,
                    roll: 0.0,
                    yaw: -4.0
                },
                zoom: 100,
            })
        );
    }
}
