use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const LABEL: &str = "local.webcamcraft.menu";

pub(super) struct LoginItem {
    declined_marker: PathBuf,
    helper: PathBuf,
    plist: PathBuf,
}

impl LoginItem {
    pub(super) fn for_user(helper: PathBuf) -> Option<Self> {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        Some(Self {
            declined_marker: home
                .join("Library/Application Support/webcamcraft/login-item-declined"),
            helper,
            plist: home.join(format!("Library/LaunchAgents/{LABEL}.plist")),
        })
    }

    pub(super) fn is_enabled(&self) -> bool {
        self.plist.is_file()
    }

    fn plist_text(&self) -> String {
        let helper = escape(&self.helper.to_string_lossy());
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{LABEL}</string>
  <key>LimitLoadToSessionType</key><string>Aqua</string>
  <key>ProgramArguments</key>
  <array>
    <string>/usr/bin/open</string>
    <string>-g</string>
    <string>{helper}</string>
  </array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
        )
    }

    pub(super) fn refresh(&self) -> io::Result<()> {
        if self.declined_marker.exists() {
            return Ok(());
        }
        self.write_plist()
    }

    pub(super) fn set_enabled(&self, enabled: bool) -> io::Result<()> {
        if enabled {
            remove_if_present(&self.declined_marker)?;
            self.write_plist()
        } else {
            remove_if_present(&self.plist)?;
            write_creating_folder("", &self.declined_marker)
        }
    }

    fn write_plist(&self) -> io::Result<()> {
        let text = self.plist_text();
        if fs::read_to_string(&self.plist).is_ok_and(|current| current == text) {
            return Ok(());
        }
        write_creating_folder(&text, &self.plist)
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn write_creating_folder(contents: &str, path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, contents)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::LoginItem;

    fn login_item(name: &str) -> (PathBuf, LoginItem) {
        let folder =
            std::env::temp_dir().join(format!("webcamcraft-login-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let item = LoginItem {
            declined_marker: folder.join("support/login-item-declined"),
            helper: PathBuf::from("/Apps/Web & Cam.app/Contents/Library/LoginItems/Menu.app"),
            plist: folder.join("LaunchAgents/local.webcamcraft.menu.plist"),
        };
        (folder, item)
    }

    #[test]
    fn starts_at_login_by_default_and_escapes_the_path() {
        let (folder, item) = login_item("default");
        item.refresh().expect("temp folder is writable");
        assert!(item.is_enabled());
        let text = fs::read_to_string(&item.plist).expect("plist was written");
        assert!(text.contains(
            "<string>/Apps/Web &amp; Cam.app/Contents/Library/LoginItems/Menu.app</string>"
        ));
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn stays_off_after_the_person_turns_it_off() {
        let (folder, item) = login_item("declined");
        item.refresh().expect("temp folder is writable");
        item.set_enabled(false).expect("temp folder is writable");
        item.refresh().expect("temp folder is writable");
        assert!(!item.is_enabled());
        item.set_enabled(true).expect("temp folder is writable");
        assert!(item.is_enabled());
        assert!(!item.declined_marker.exists());
        let _ = fs::remove_dir_all(folder);
    }
}
