use super::canvas::Canvas;
use super::menu_bar_look::MenuBarLook;
use super::paint::{Paint, color};
use super::shape::Shape;

const LENS: [f32; 2] = [0.5, 0.42];

pub(crate) fn menu_bar_icon(look: MenuBarLook, size: u16) -> Vec<u8> {
    let ink = Paint::Solid(color(1.0, 0x00_0000));
    let mut canvas = Canvas::new(size);
    canvas.fill(
        &ink,
        &Shape::RoundedRect {
            center: LENS,
            half: [0.40, 0.31],
            radius: 0.13,
        },
    );
    canvas.erase(&Shape::Circle {
        center: LENS,
        radius: 0.205,
    });
    if look == MenuBarLook::Asleep {
        canvas.fill(
            &ink,
            &Shape::Circle {
                center: LENS,
                radius: 0.125,
            },
        );
        canvas.erase(&Shape::Circle {
            center: [LENS[0] + 0.07, LENS[1] - 0.055],
            radius: 0.105,
        });
    } else {
        canvas.fill(
            &ink,
            &Shape::Circle {
                center: LENS,
                radius: 0.1,
            },
        );
    }
    canvas.fill(
        &ink,
        &Shape::RoundedRect {
            center: [0.5, 0.79],
            half: [0.065, 0.07],
            radius: 0.0,
        },
    );
    canvas.fill(
        &ink,
        &Shape::RoundedRect {
            center: [0.5, 0.885],
            half: [0.27, 0.05],
            radius: 0.05,
        },
    );
    if look == MenuBarLook::Offline {
        canvas.fade(0.45);
    }
    canvas.into_rgba()
}

#[cfg(test)]
mod tests {
    use super::menu_bar_icon;
    use crate::artwork::MenuBarLook;

    fn alpha_at(column: usize, rgba: &[u8], row: usize) -> u8 {
        rgba[(row * 36 + column) * 4 + 3]
    }

    #[test]
    fn draws_a_template_glyph_with_an_open_lens() {
        let rgba = menu_bar_icon(MenuBarLook::Awake, 36);
        assert_eq!(rgba.len(), 36 * 36 * 4);
        assert!(rgba.chunks(4).all(|pixel| pixel[..3] == [0, 0, 0]));
        assert_eq!(alpha_at(18, &rgba, 15), 255);
        assert_eq!(alpha_at(18, &rgba, 10), 0);
        assert_eq!(alpha_at(0, &rgba, 0), 0);
    }

    #[test]
    fn closes_the_lens_while_the_camera_sleeps() {
        let rgba = menu_bar_icon(MenuBarLook::Asleep, 36);
        assert_eq!(alpha_at(15, &rgba, 17), 255);
        assert_eq!(alpha_at(20, &rgba, 13), 0);
    }

    #[test]
    fn dims_the_whole_glyph_evenly_while_offline() {
        let rgba = menu_bar_icon(MenuBarLook::Offline, 36);
        let darkest = rgba.chunks(4).map(|pixel| pixel[3]).max();
        assert_eq!(darkest, Some(115));
    }
}
