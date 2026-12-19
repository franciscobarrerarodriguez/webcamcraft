pub(crate) enum Paint {
    #[cfg(test)]
    Radial {
        center: [f32; 2],
        inner: [f32; 4],
        outer: [f32; 4],
        radius: f32,
    },
    Solid([f32; 4]),
    #[cfg(test)]
    Vertical {
        bottom: [f32; 4],
        bottom_at: f32,
        top: [f32; 4],
        top_at: f32,
    },
}

impl Paint {
    pub(crate) fn color_at(&self, point: [f32; 2]) -> [f32; 4] {
        match *self {
            #[cfg(test)]
            Self::Radial {
                center,
                inner,
                outer,
                radius,
            } => {
                let reach = (point[0] - center[0]).hypot(point[1] - center[1]);
                mix(inner, outer, (reach / radius).clamp(0.0, 1.0))
            }
            Self::Solid(color) => {
                let _ = point;
                color
            }
            #[cfg(test)]
            Self::Vertical {
                bottom,
                bottom_at,
                top,
                top_at,
            } => mix(
                top,
                bottom,
                ((point[1] - top_at) / (bottom_at - top_at)).clamp(0.0, 1.0),
            ),
        }
    }
}

pub(crate) fn color(alpha: f32, hex: u32) -> [f32; 4] {
    let [_, red, green, blue] = hex.to_be_bytes();
    [
        f32::from(red) / 255.0,
        f32::from(green) / 255.0,
        f32::from(blue) / 255.0,
        alpha,
    ]
}

#[cfg(test)]
fn mix(start: [f32; 4], end: [f32; 4], weight: f32) -> [f32; 4] {
    std::array::from_fn(|channel| start[channel] + (end[channel] - start[channel]) * weight)
}
