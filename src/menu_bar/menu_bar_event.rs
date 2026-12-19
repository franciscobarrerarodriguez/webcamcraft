use tray_icon::menu::MenuEvent;

pub(super) enum MenuBarEvent {
    CameraChanged,
    Menu(MenuEvent),
}
