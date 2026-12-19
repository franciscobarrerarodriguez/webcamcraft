use tray_icon::menu::{
    CheckMenuItem, IsMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu,
};

use super::menu_action::MenuAction;
use super::menu_view::MenuView;
use crate::camera::PRESET_SLOTS;
use crate::proto::{AiMode, HumanFraming};

pub(super) struct TrayMenu {
    ai_modes: Vec<(AiMode, CheckMenuItem)>,
    ai_submenu: Submenu,
    login: CheckMenuItem,
    menu: Menu,
    open: MenuItem,
    presets: Vec<MenuItem>,
    quit: MenuItem,
    reset: MenuItem,
    sleep: MenuItem,
    status: MenuItem,
}

impl TrayMenu {
    pub(super) fn action(&self, id: &MenuId) -> Option<MenuAction> {
        if let Some((mode, _)) = self.ai_modes.iter().find(|(_, item)| item.id() == id) {
            return Some(MenuAction::AiMode(*mode));
        }
        if let Some(slot) = self.presets.iter().position(|item| item.id() == id) {
            return Some(MenuAction::Preset(slot));
        }
        [
            (self.login.id(), MenuAction::StartAtLogin),
            (self.open.id(), MenuAction::OpenWindow),
            (self.quit.id(), MenuAction::Quit),
            (self.reset.id(), MenuAction::ResetView),
            (self.sleep.id(), MenuAction::ToggleSleep),
        ]
        .into_iter()
        .find(|(item, _)| *item == id)
        .map(|(_, action)| action)
    }

    pub(super) fn apply(&self, view: &MenuView) {
        self.status.set_text(&view.status);
        self.sleep.set_text(view.sleep_label);
        self.sleep.set_enabled(view.connected);
        self.ai_submenu.set_enabled(view.connected);
        for (mode, item) in &self.ai_modes {
            item.set_checked(view.ai_mode == Some(*mode));
        }
        for item in &self.presets {
            item.set_enabled(view.connected);
        }
        self.reset.set_enabled(view.connected);
        self.login.set_enabled(view.login_enabled.is_some());
        self.login.set_checked(view.login_enabled == Some(true));
    }

    pub(super) fn menu(&self) -> &Menu {
        &self.menu
    }

    pub(super) fn new() -> Self {
        let ai_modes: Vec<(AiMode, CheckMenuItem)> = std::iter::once(AiMode::Off)
            .chain(HumanFraming::ALL.map(AiMode::Human))
            .chain(AiMode::SCENES)
            .map(|mode| (mode, CheckMenuItem::new(label(mode), true, false, None)))
            .collect();
        let ai_submenu = Submenu::new("AI tracking", false);
        for (index, (_, item)) in ai_modes.iter().enumerate() {
            if index == 1 || index == 1 + HumanFraming::ALL.len() {
                append(&[&PredefinedMenuItem::separator()], |items| {
                    ai_submenu.append_items(items)
                });
            }
            append(&[item], |items| ai_submenu.append_items(items));
        }
        let presets: Vec<MenuItem> = (1..=PRESET_SLOTS)
            .map(|number| MenuItem::new(format!("Go to preset {number}"), false, None))
            .collect();
        let menu = Self {
            ai_modes,
            ai_submenu,
            login: CheckMenuItem::new("Start at login", false, false, None),
            menu: Menu::new(),
            open: MenuItem::new("Open WebcamCraft…", true, None),
            presets,
            quit: MenuItem::new("Quit menu bar icon", true, None),
            reset: MenuItem::new("Reset view", false, None),
            sleep: MenuItem::new("Wake camera", false, None),
            status: MenuItem::new("Looking for the camera…", false, None),
        };
        let separator = PredefinedMenuItem::separator();
        let mut items: Vec<&dyn IsMenuItem> = vec![
            &menu.status,
            &separator,
            &menu.sleep,
            &menu.ai_submenu,
            &separator,
        ];
        items.extend(menu.presets.iter().map(|item| item as &dyn IsMenuItem));
        items.extend([
            &menu.reset as &dyn IsMenuItem,
            &separator,
            &menu.open,
            &menu.login,
            &separator,
            &menu.quit,
        ]);
        append(&items, |items| menu.menu.append_items(items));
        menu
    }
}

fn append(
    items: &[&dyn IsMenuItem],
    target: impl FnOnce(&[&dyn IsMenuItem]) -> tray_icon::menu::Result<()>,
) {
    if let Err(error) = target(items) {
        log::warn!("could not build the menu: {error}");
    }
}

fn label(mode: AiMode) -> String {
    match mode {
        AiMode::Human(framing) => format!("Human · {}", framing.label()),
        other => other.label().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::label;
    use crate::proto::{AiMode, HumanFraming};

    #[test]
    fn names_human_framings_after_the_mode() {
        assert_eq!(
            label(AiMode::Human(HumanFraming::CloseUp)),
            "Human · Close-up"
        );
        assert_eq!(label(AiMode::Off), "Off");
        assert_eq!(label(AiMode::Hand), "Hand tracking");
    }
}
