use std::sync::Arc;

use tray_icon::menu::MenuEvent;
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

use super::bundle_paths::BundlePaths;
use super::login_item::LoginItem;
use super::menu_action::MenuAction;
use super::menu_bar_event::MenuBarEvent;
use super::menu_view::MenuView;
use super::open_in_background;
use super::tray_menu::TrayMenu;
use crate::artwork::{MenuBarLook, menu_bar_icon};
use crate::camera::{CameraCommand, CameraLink};
use crate::proto::{Command, RunState};

const ICON_PIXELS: u16 = 36;
const WINDOW_BUNDLE_ID: &str = "local.webcamcraft";

pub(super) struct MenuBarApp {
    icon: Option<TrayIcon>,
    link: CameraLink,
    login: Option<LoginItem>,
    menu: Option<TrayMenu>,
    paths: Option<BundlePaths>,
    shown: Option<MenuView>,
}

impl MenuBarApp {
    fn act(&self, action: MenuAction, event_loop: &ActiveEventLoop) {
        match action {
            MenuAction::AiMode(mode) => self.link.send(CameraCommand::Send(Command::AiMode(mode))),
            MenuAction::OpenWindow => open_in_background(match &self.paths {
                Some(paths) => vec![paths.window.clone().into_os_string()],
                None => vec!["-b".into(), WINDOW_BUNDLE_ID.into()],
            }),
            MenuAction::Preset(slot) => self.link.send(CameraCommand::RecallPreset(slot)),
            MenuAction::Quit => event_loop.exit(),
            MenuAction::ResetView => self.link.send(CameraCommand::ResetView),
            MenuAction::StartAtLogin => {
                if let Some(login) = &self.login
                    && let Err(error) = login.set_enabled(!login.is_enabled())
                {
                    log::warn!("could not change the login item: {error}");
                }
            }
            MenuAction::ToggleSleep => {
                let target = if self.link.snapshot().run_state == Some(RunState::Awake) {
                    RunState::Asleep
                } else {
                    RunState::Awake
                };
                self.link
                    .send(CameraCommand::Send(Command::RunState(target)));
            }
        }
    }

    fn create_tray(&mut self) {
        let menu = TrayMenu::new();
        let Some(icon) = icon(MenuBarLook::Offline) else {
            return;
        };
        match TrayIconBuilder::new()
            .with_menu(Box::new(menu.menu().clone()))
            .with_icon_templated(icon)
            .with_tooltip("WebcamCraft")
            .build()
        {
            Ok(tray) => {
                self.icon = Some(tray);
                self.menu = Some(menu);
            }
            Err(error) => log::error!("could not add the menu bar icon: {error}"),
        }
    }

    pub(super) fn new(event_loop: &EventLoop<MenuBarEvent>) -> Self {
        let proxy = event_loop.create_proxy();
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            let _ = proxy.send_event(MenuBarEvent::Menu(event));
        })));
        let proxy = event_loop.create_proxy();
        let link = CameraLink::spawn(move || {
            let _ = proxy.send_event(MenuBarEvent::CameraChanged);
        });
        let paths = BundlePaths::current();
        let login = paths
            .as_ref()
            .and_then(|paths| LoginItem::for_user(paths.helper.clone()));
        if let Some(login) = &login
            && let Err(error) = login.refresh()
        {
            log::warn!("could not set up start at login: {error}");
        }
        Self {
            icon: None,
            link,
            login,
            menu: None,
            paths,
            shown: None,
        }
    }

    fn show(&mut self, force: bool) {
        let login_enabled = self.login.as_ref().map(LoginItem::is_enabled);
        let view = MenuView::new(login_enabled, &self.link.snapshot());
        if !force && self.shown.as_ref() == Some(&view) {
            return;
        }
        if let Some(menu) = &self.menu {
            menu.apply(&view);
        }
        let look_changed = self.shown.as_ref().map(|shown| shown.look) != Some(view.look);
        if look_changed
            && let Some(tray) = &self.icon
            && let Err(error) = tray.set_icon_templated(icon(view.look))
        {
            log::warn!("could not update the menu bar icon: {error}");
        }
        self.shown = Some(view);
    }
}

impl ApplicationHandler<MenuBarEvent> for MenuBarApp {
    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::Init) {
            self.create_tray();
            self.show(true);
        }
    }

    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: MenuBarEvent) {
        match event {
            MenuBarEvent::CameraChanged => self.show(false),
            MenuBarEvent::Menu(event) => {
                let action = self.menu.as_ref().and_then(|menu| menu.action(event.id()));
                if let Some(action) = action {
                    self.act(action, event_loop);
                }
                self.show(true);
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        _event: WindowEvent,
    ) {
    }
}

fn icon(look: MenuBarLook) -> Option<Icon> {
    let pixels = u32::from(ICON_PIXELS);
    Icon::from_rgba_with_scale(menu_bar_icon(look, ICON_PIXELS), pixels, pixels, 2.0)
        .inspect_err(|error| log::warn!("could not make the menu bar icon: {error}"))
        .ok()
}
