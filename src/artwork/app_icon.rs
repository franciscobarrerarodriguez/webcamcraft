use super::canvas::Canvas;
use super::paint::{Paint, color};
use super::shape::Shape;

const ACCENT: u32 = 0xFF_8A3D;
const BRACKET_LENGTH: f32 = 0.085;
const BRACKET_THICKNESS: f32 = 0.022;
const HEAD: [f32; 2] = [0.5, 0.44];

pub(crate) fn app_icon(size: u16) -> Vec<u8> {
    let mut canvas = Canvas::new(size);
    canvas.shadow(
        0.018,
        &Paint::Solid(color(0.4, 0x00_0000)),
        &Shape::Squircle {
            center: [0.5, 0.512],
            half: 0.4,
        },
    );
    canvas.fill(
        &Paint::Vertical {
            bottom: color(1.0, 0x0E_1014),
            bottom_at: 0.9,
            top: color(1.0, 0x2F_3542),
            top_at: 0.1,
        },
        &Shape::Squircle {
            center: [0.5, 0.5],
            half: 0.4023,
        },
    );
    canvas.fill(
        &Paint::Radial {
            center: HEAD,
            inner: color(0.42, ACCENT),
            outer: color(0.0, ACCENT),
            radius: 0.34,
        },
        &Shape::Squircle {
            center: [0.5, 0.5],
            half: 0.4023,
        },
    );
    brackets(&mut canvas);
    camera(&mut canvas);
    lens(&mut canvas);
    canvas.into_rgba()
}

fn brackets(canvas: &mut Canvas) {
    let ink = Paint::Solid(color(1.0, ACCENT));
    for (corner_x, direction_x) in [(0.215, 1.0), (0.785, -1.0)] {
        for (corner_y, direction_y) in [(0.215, 1.0), (0.785, -1.0)] {
            let arm = |along_x: bool| Shape::RoundedRect {
                center: if along_x {
                    [
                        corner_x + direction_x * (BRACKET_LENGTH / 2.0 - BRACKET_THICKNESS / 2.0),
                        corner_y,
                    ]
                } else {
                    [
                        corner_x,
                        corner_y + direction_y * (BRACKET_LENGTH / 2.0 - BRACKET_THICKNESS / 2.0),
                    ]
                },
                half: if along_x {
                    [BRACKET_LENGTH / 2.0, BRACKET_THICKNESS / 2.0]
                } else {
                    [BRACKET_THICKNESS / 2.0, BRACKET_LENGTH / 2.0]
                },
                radius: BRACKET_THICKNESS / 2.0,
            };
            canvas.fill(&ink, &arm(true));
            canvas.fill(&ink, &arm(false));
        }
    }
}

fn camera(canvas: &mut Canvas) {
    let metal = |bottom: u32, top: u32, top_at: f32, bottom_at: f32| Paint::Vertical {
        bottom: color(1.0, bottom),
        bottom_at,
        top: color(1.0, top),
        top_at,
    };
    canvas.fill(
        &metal(0x6E_737D, 0x9A_A0AB, 0.62, 0.72),
        &Shape::RoundedRect {
            center: [0.5, 0.665],
            half: [0.05, 0.06],
            radius: 0.012,
        },
    );
    canvas.shadow(
        0.02,
        &Paint::Solid(color(0.45, 0x00_0000)),
        &Shape::RoundedRect {
            center: [0.5, 0.755],
            half: [0.19, 0.04],
            radius: 0.04,
        },
    );
    canvas.fill(
        &metal(0xB1_B6C0, 0xEC_EEF2, 0.715, 0.795),
        &Shape::RoundedRect {
            center: [0.5, 0.75],
            half: [0.19, 0.04],
            radius: 0.04,
        },
    );
    canvas.shadow(
        0.03,
        &Paint::Solid(color(0.5, 0x00_0000)),
        &Shape::RoundedRect {
            center: [HEAD[0], HEAD[1] + 0.015],
            half: [0.25, 0.2],
            radius: 0.085,
        },
    );
    canvas.fill(
        &metal(0xC2_C7D0, 0xFB_FBFD, 0.24, 0.64),
        &Shape::RoundedRect {
            center: HEAD,
            half: [0.25, 0.2],
            radius: 0.085,
        },
    );
    canvas.fill(
        &Paint::Solid(color(1.0, ACCENT)),
        &Shape::Circle {
            center: [0.695, 0.315],
            radius: 0.016,
        },
    );
}

fn lens(canvas: &mut Canvas) {
    canvas.fill(
        &Paint::Solid(color(1.0, 0x14_161B)),
        &Shape::Circle {
            center: HEAD,
            radius: 0.152,
        },
    );
    canvas.fill(
        &Paint::Solid(color(1.0, 0x3C_4250)),
        &Shape::Ring {
            center: HEAD,
            inner: 0.117,
            outer: 0.128,
        },
    );
    canvas.fill(
        &Paint::Radial {
            center: [0.47, 0.41],
            inner: color(1.0, 0x6A_8BFF),
            outer: color(1.0, 0x15_1932),
            radius: 0.14,
        },
        &Shape::Circle {
            center: HEAD,
            radius: 0.11,
        },
    );
    canvas.fill(
        &Paint::Solid(color(1.0, 0x07_080C)),
        &Shape::Circle {
            center: HEAD,
            radius: 0.047,
        },
    );
    canvas.fill(
        &Paint::Solid(color(0.9, 0xFF_FFFF)),
        &Shape::Circle {
            center: [0.457, 0.397],
            radius: 0.023,
        },
    );
    canvas.fill(
        &Paint::Solid(color(0.45, 0xFF_FFFF)),
        &Shape::Circle {
            center: [0.538, 0.482],
            radius: 0.011,
        },
    );
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::BufWriter;
    use std::path::Path;

    use super::app_icon;
    use crate::artwork::{MenuBarLook, menu_bar_icon};

    fn write_png(path: &Path, rgba: &[u8], size: u16) {
        let file = File::create(path).expect("the output folder exists");
        let mut encoder = png::Encoder::new(BufWriter::new(file), size.into(), size.into());
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        writer.write_image_data(rgba).expect("png data");
    }

    #[test]
    fn leaves_a_transparent_margin_around_the_squircle() {
        let rgba = app_icon(64);
        assert_eq!(rgba[3], 0);
        assert_eq!(rgba[(32 * 64 + 32) * 4 + 3], 255);
    }

    #[test]
    #[ignore = "writes the icon images into resources/img"]
    fn renders_the_icons() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/img");
        std::fs::create_dir_all(&folder).expect("resources/img can be created");
        write_png(&folder.join("app-icon.png"), &app_icon(1024), 1024);
        for (look, name) in [
            (MenuBarLook::Asleep, "menu-bar-icon-asleep.png"),
            (MenuBarLook::Awake, "menu-bar-icon.png"),
            (MenuBarLook::Offline, "menu-bar-icon-offline.png"),
        ] {
            write_png(&folder.join(name), &menu_bar_icon(look, 36), 36);
        }
    }
}
