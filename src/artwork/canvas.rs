use super::paint::Paint;
use super::shape::Shape;

pub(crate) struct Canvas {
    pixels: Vec<[f32; 4]>,
    size: u16,
}

impl Canvas {
    fn coverage(&self, distance: f32, softness: f32) -> f32 {
        let edge = softness.max(0.5 / f32::from(self.size));
        ((edge - distance) / (2.0 * edge)).clamp(0.0, 1.0)
    }

    pub(crate) fn erase(&mut self, shape: &Shape) {
        self.paint(&Paint::Solid([0.0; 4]), shape, 0.0);
    }

    pub(crate) fn fade(&mut self, opacity: f32) {
        for pixel in &mut self.pixels {
            for channel in pixel.iter_mut() {
                *channel *= opacity;
            }
        }
    }

    pub(crate) fn fill(&mut self, paint: &Paint, shape: &Shape) {
        self.paint(paint, shape, 0.0);
    }

    pub(crate) fn into_rgba(self) -> Vec<u8> {
        self.pixels
            .into_iter()
            .flat_map(|[red, green, blue, alpha]| {
                let straight = |channel: f32| {
                    if alpha > 0.0 {
                        to_byte(channel / alpha)
                    } else {
                        0
                    }
                };
                [
                    straight(red),
                    straight(green),
                    straight(blue),
                    to_byte(alpha),
                ]
            })
            .collect()
    }

    pub(crate) fn new(size: u16) -> Self {
        Self {
            pixels: vec![[0.0; 4]; usize::from(size) * usize::from(size)],
            size,
        }
    }

    fn paint(&mut self, brush: &Paint, shape: &Shape, softness: f32) {
        let scale = f32::from(self.size);
        let erasing = matches!(brush, Paint::Solid(color) if color[3] == 0.0);
        for row in 0..self.size {
            for column in 0..self.size {
                let point = [
                    (f32::from(column) + 0.5) / scale,
                    (f32::from(row) + 0.5) / scale,
                ];
                let coverage = self.coverage(shape.distance(point), softness);
                if coverage <= 0.0 {
                    continue;
                }
                let index = usize::from(row) * usize::from(self.size) + usize::from(column);
                let pixel = &mut self.pixels[index];
                if erasing {
                    for channel in pixel.iter_mut() {
                        *channel *= 1.0 - coverage;
                    }
                    continue;
                }
                let [red, green, blue, alpha] = brush.color_at(point);
                let opacity = alpha * coverage;
                let source = [red * opacity, green * opacity, blue * opacity, opacity];
                for (channel, value) in pixel.iter_mut().zip(source) {
                    *channel = value + *channel * (1.0 - opacity);
                }
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn shadow(&mut self, blur: f32, paint: &Paint, shape: &Shape) {
        self.paint(paint, shape, blur);
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to 0..=255 before the cast"
)]
fn to_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
