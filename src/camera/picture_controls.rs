use super::camera_error::CameraError;
use super::control_bus::ControlBus;
use super::image_control_state::ImageControlState;
use super::image_settings::ImageSettings;
use crate::proto::{ControlStyle, ImageControl, ProtoError, UvcGet};
use crate::usb::ControlTransport;

pub(crate) fn load<T: ControlTransport>(bus: &ControlBus<T>) -> ImageSettings {
    let supported = supported(bus);
    if supported.is_empty() {
        return ImageSettings::Unavailable(
            "This camera did not describe any picture controls.".into(),
        );
    }
    let controls: Vec<_> = supported
        .into_iter()
        .filter_map(|control| match read(bus, control) {
            Ok(state) => Some(state),
            Err(error) => {
                log::debug!("skipping {control:?}: {error}");
                None
            }
        })
        .collect();
    if controls.is_empty() {
        ImageSettings::Unavailable("The camera rejected every picture-control read.".into())
    } else {
        ImageSettings::Loaded(controls)
    }
}

pub(crate) fn read<T: ControlTransport>(
    bus: &ControlBus<T>,
    control: ImageControl,
) -> Result<ImageControlState, CameraError> {
    let value = read_value(bus, control, UvcGet::Current)?;
    let optional = |request| read_value(bus, control, request).ok();
    let (min, max, step) = match control.style() {
        ControlStyle::Slider => (
            optional(UvcGet::Minimum).unwrap_or(value),
            optional(UvcGet::Maximum).unwrap_or(value),
            optional(UvcGet::Resolution).unwrap_or(1).max(1),
        ),
        ControlStyle::Choice(_) | ControlStyle::Toggle => {
            (0, 1, optional(UvcGet::Resolution).unwrap_or(0))
        }
    };
    Ok(ImageControlState {
        control,
        default: optional(UvcGet::Default).unwrap_or(value),
        max,
        min,
        step,
        value,
    })
}

fn read_value<T: ControlTransport>(
    bus: &ControlBus<T>,
    control: ImageControl,
    request: UvcGet,
) -> Result<i32, CameraError> {
    let address = bus.address(control.selector(), control.unit())?;
    let mut raw = [0u8; 4];
    let length = bus.get(address, &mut raw[..control.size()], request)?;
    control
        .decode(&raw[..length])
        .ok_or(CameraError::Protocol(ProtoError::Truncated))
}

pub(crate) fn refresh<T: ControlTransport>(
    bus: &ControlBus<T>,
    changed: ImageControl,
    controls: &mut [ImageControlState],
) {
    for entry in controls {
        if entry.control == changed || entry.control.auto_partner() == Some(changed) {
            match read(bus, entry.control) {
                Ok(fresh) => *entry = fresh,
                Err(error) => log::debug!("re-read of {:?} failed: {error}", entry.control),
            }
        }
    }
}

pub(crate) fn reset<T: ControlTransport>(bus: &ControlBus<T>) -> Result<(), CameraError> {
    let (switches, values): (Vec<_>, Vec<_>) = supported(bus)
        .into_iter()
        .partition(|control| control.style() == ControlStyle::Toggle);
    for control in switches.into_iter().chain(values) {
        let state = read(bus, control)?;
        let gated_by_auto = control.auto_partner().is_some_and(|auto| {
            read(bus, auto).is_ok_and(|auto_state| auto.is_on(auto_state.value))
        });
        if !gated_by_auto {
            write(bus, control, state.default)?;
        }
    }
    Ok(())
}

pub(crate) fn supported<T: ControlTransport>(bus: &ControlBus<T>) -> Vec<ImageControl> {
    ImageControl::ALL
        .into_iter()
        .filter(|&control| bus.supports(control))
        .collect()
}

pub(crate) fn write<T: ControlTransport>(
    bus: &ControlBus<T>,
    control: ImageControl,
    value: i32,
) -> Result<(), CameraError> {
    let address = bus.address(control.selector(), control.unit())?;
    bus.set(address, &control.encode(value))
}

#[cfg(test)]
mod tests {
    use super::load;
    use crate::camera::control_bus::ControlBus;
    use crate::camera::image_settings::ImageSettings;
    use crate::test_support::FakeTransport;

    #[test]
    fn reports_a_camera_that_describes_no_picture_controls() {
        let bus = ControlBus::new(FakeTransport::default());
        assert!(matches!(load(&bus), ImageSettings::Unavailable(_)));
    }
}
