pub(crate) enum Shape {
    Circle {
        center: [f32; 2],
        radius: f32,
    },
    #[cfg(test)]
    Ring {
        center: [f32; 2],
        inner: f32,
        outer: f32,
    },
    RoundedRect {
        center: [f32; 2],
        half: [f32; 2],
        radius: f32,
    },
    #[cfg(test)]
    Squircle {
        center: [f32; 2],
        half: f32,
    },
}

impl Shape {
    pub(crate) fn distance(&self, point: [f32; 2]) -> f32 {
        match *self {
            Self::Circle { center, radius } => length(point, center) - radius,
            #[cfg(test)]
            Self::Ring {
                center,
                inner,
                outer,
            } => {
                let reach = length(point, center);
                (reach - outer).max(inner - reach)
            }
            Self::RoundedRect {
                center,
                half,
                radius,
            } => {
                let across = (point[0] - center[0]).abs() - (half[0] - radius);
                let down = (point[1] - center[1]).abs() - (half[1] - radius);
                let outside = across.max(0.0).hypot(down.max(0.0));
                outside + across.max(down).min(0.0) - radius
            }
            #[cfg(test)]
            Self::Squircle { center, half } => {
                let across = ((point[0] - center[0]) / half).abs();
                let down = ((point[1] - center[1]) / half).abs();
                let reach = (across.powi(5) + down.powi(5)).powf(0.2);
                (reach - 1.0) * half
            }
        }
    }
}

fn length(point: [f32; 2], center: [f32; 2]) -> f32 {
    (point[0] - center[0]).hypot(point[1] - center[1])
}
