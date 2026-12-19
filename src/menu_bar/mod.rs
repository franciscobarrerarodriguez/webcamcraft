mod bundle_paths;
mod login_item;
mod menu_action;
mod menu_bar_app;
mod menu_bar_event;
mod menu_view;
mod tray_menu;

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;
use std::thread;

use winit::error::EventLoopError;
use winit::event_loop::EventLoop;
use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};

use bundle_paths::BundlePaths;
use menu_bar_app::MenuBarApp;
use menu_bar_event::MenuBarEvent;

const MENU_BAR_EXECUTABLE: &str = "webcamcraft-menu";
const MENU_BAR_FLAG: &str = "--menu-bar";

pub(crate) fn is_requested() -> bool {
    let mut arguments = std::env::args_os();
    let program = arguments.next();
    program.as_deref().map(Path::new).and_then(Path::file_name)
        == Some(OsStr::new(MENU_BAR_EXECUTABLE))
        || arguments.any(|argument| argument == MENU_BAR_FLAG)
}

pub(crate) fn launch_helper() {
    let Some(paths) = BundlePaths::current() else {
        return;
    };
    open_in_background(vec!["-g".into(), paths.helper.into_os_string()]);
}

fn open_in_background(arguments: Vec<std::ffi::OsString>) {
    let spawned = thread::Builder::new().name("open".into()).spawn(move || {
        match Command::new("/usr/bin/open").args(&arguments).status() {
            Ok(status) if status.success() => {}
            Ok(status) => log::warn!("open {arguments:?} exited with {status}"),
            Err(error) => log::warn!("could not run open: {error}"),
        }
    });
    if let Err(error) = spawned {
        log::warn!("could not start the open thread: {error}");
    }
}

pub(crate) fn run() -> Result<(), EventLoopError> {
    let event_loop = EventLoop::<MenuBarEvent>::with_user_event()
        .with_activation_policy(ActivationPolicy::Accessory)
        .with_default_menu(false)
        .build()?;
    let mut app = MenuBarApp::new(&event_loop);
    event_loop.run_app(&mut app)
}
