use egui::{Color32, Sense, Stroke, Ui, Vec2, vec2};

const SIZE: f32 = 132.0;
const KNOB_RADIUS: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum JoystickEvent {
    Held(Vec2),
    Idle,
    Released,
}

pub(crate) fn joystick(ui: &mut Ui, enabled: bool) -> JoystickEvent {
    let sense = if enabled {
        Sense::drag()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(SIZE, SIZE), sense);
    let center = rect.center();
    let travel = SIZE / 2.0 - KNOB_RADIUS;

    let deflection = match response.interact_pointer_pos() {
        Some(pointer) if response.dragged() => {
            let offset = pointer - center;
            let clamped = if offset.length() > travel {
                offset.normalized() * travel
            } else {
                offset
            };
            Some(clamped / travel)
        }
        _ => None,
    };

    let visuals = ui.visuals();
    let pad = visuals.widgets.inactive.bg_fill;
    let rim = visuals.widgets.noninteractive.bg_stroke;
    let knob = if !enabled {
        visuals.widgets.noninteractive.weak_bg_fill
    } else if deflection.is_some() {
        visuals.selection.bg_fill
    } else {
        visuals.widgets.active.bg_fill
    };
    let painter = ui.painter_at(rect);
    painter.circle_filled(center, SIZE / 2.0 - 1.0, pad);
    painter.circle_stroke(center, SIZE / 2.0 - 1.0, rim);
    let guide = Stroke::new(1.0, Color32::from_white_alpha(18));
    painter.line_segment(
        [center - vec2(travel, 0.0), center + vec2(travel, 0.0)],
        guide,
    );
    painter.line_segment(
        [center - vec2(0.0, travel), center + vec2(0.0, travel)],
        guide,
    );
    painter.circle_filled(
        center + deflection.unwrap_or_default() * travel,
        KNOB_RADIUS,
        knob,
    );

    match deflection {
        Some(deflection) => JoystickEvent::Held(deflection),
        None if response.drag_stopped() => JoystickEvent::Released,
        None => JoystickEvent::Idle,
    }
}
