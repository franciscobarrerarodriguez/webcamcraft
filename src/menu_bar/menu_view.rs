use crate::artwork::MenuBarLook;
use crate::camera::{CameraState, Connection};
use crate::proto::{AiMode, RunState};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct MenuView {
    pub(super) ai_mode: Option<AiMode>,
    pub(super) connected: bool,
    pub(super) login_enabled: Option<bool>,
    pub(super) look: MenuBarLook,
    pub(super) sleep_label: &'static str,
    pub(super) status: String,
}

impl MenuView {
    pub(super) fn new(login_enabled: Option<bool>, state: &CameraState) -> Self {
        let asleep = state.run_state == Some(RunState::Asleep);
        let (connected, look, status) = match &state.connection {
            Connection::Connected { model } => {
                let (look, mood) = match state.run_state {
                    Some(RunState::Asleep) => (MenuBarLook::Asleep, " · asleep"),
                    Some(RunState::Awake) => (MenuBarLook::Awake, " · awake"),
                    None => (MenuBarLook::Awake, ""),
                };
                (true, look, format!("{model}{mood}"))
            }
            Connection::Failed(reason) => (
                false,
                MenuBarLook::Offline,
                format!("Camera error: {reason}"),
            ),
            Connection::Searching => (
                false,
                MenuBarLook::Offline,
                "Looking for the camera…".to_owned(),
            ),
        };
        Self {
            ai_mode: state.ai_mode,
            connected,
            login_enabled,
            look,
            sleep_label: if connected && !asleep {
                "Put camera to sleep"
            } else {
                "Wake camera"
            },
            status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MenuView;
    use crate::artwork::MenuBarLook;
    use crate::camera::{CameraState, Connection};
    use crate::proto::{AiMode, HumanFraming, RunState};

    fn connected(run_state: Option<RunState>) -> CameraState {
        CameraState {
            ai_mode: Some(AiMode::Human(HumanFraming::UpperBody)),
            connection: Connection::Connected {
                model: "OBSBOT Tiny 2",
            },
            run_state,
            ..CameraState::default()
        }
    }

    #[test]
    fn shows_an_awake_camera_and_offers_sleep() {
        let view = MenuView::new(Some(true), &connected(Some(RunState::Awake)));
        assert_eq!(view.status, "OBSBOT Tiny 2 · awake");
        assert_eq!(view.look, MenuBarLook::Awake);
        assert_eq!(view.sleep_label, "Put camera to sleep");
        assert_eq!(view.ai_mode, Some(AiMode::Human(HumanFraming::UpperBody)));
    }

    #[test]
    fn shows_a_sleeping_camera_and_offers_wake() {
        let view = MenuView::new(Some(false), &connected(Some(RunState::Asleep)));
        assert_eq!(view.status, "OBSBOT Tiny 2 · asleep");
        assert_eq!(view.look, MenuBarLook::Asleep);
        assert_eq!(view.sleep_label, "Wake camera");
    }

    #[test]
    fn dims_the_icon_while_no_camera_is_plugged_in() {
        let view = MenuView::new(None, &CameraState::default());
        assert!(!view.connected);
        assert_eq!(view.look, MenuBarLook::Offline);
        assert_eq!(view.status, "Looking for the camera…");
    }
}
