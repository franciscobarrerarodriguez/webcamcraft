use std::path::{Path, PathBuf};

const HELPER_BUNDLE: &str = "Contents/Library/LoginItems/WebcamCraft Menu.app";

#[derive(Debug, Eq, PartialEq)]
pub(super) struct BundlePaths {
    pub(super) helper: PathBuf,
    pub(super) window: PathBuf,
}

impl BundlePaths {
    pub(super) fn current() -> Option<Self> {
        let executable = std::env::current_exe().ok()?;
        Self::from_helper(&executable)
            .or_else(|| Self::from_window(&executable).filter(|paths| paths.helper.is_dir()))
    }

    fn from_helper(executable: &Path) -> Option<Self> {
        let helper = executable.ancestors().nth(3)?;
        let window = helper.ancestors().nth(4)?;
        (window.join(HELPER_BUNDLE) == helper && is_bundle(window)).then(|| Self {
            helper: helper.to_path_buf(),
            window: window.to_path_buf(),
        })
    }

    fn from_window(executable: &Path) -> Option<Self> {
        let window = executable.ancestors().nth(3)?;
        is_bundle(window).then(|| Self {
            helper: window.join(HELPER_BUNDLE),
            window: window.to_path_buf(),
        })
    }
}

fn is_bundle(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "app")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::BundlePaths;

    const WINDOW: &str = "/Applications/WebcamCraft.app";
    const HELPER: &str =
        "/Applications/WebcamCraft.app/Contents/Library/LoginItems/WebcamCraft Menu.app";

    #[test]
    fn finds_the_window_app_from_the_helper() {
        let executable = Path::new(HELPER).join("Contents/MacOS/webcamcraft-menu");
        assert_eq!(
            BundlePaths::from_helper(&executable),
            Some(BundlePaths {
                helper: HELPER.into(),
                window: WINDOW.into(),
            })
        );
    }

    #[test]
    fn finds_the_helper_inside_the_window_app() {
        let executable = Path::new(WINDOW).join("Contents/MacOS/webcamcraft");
        assert_eq!(
            BundlePaths::from_window(&executable).map(|paths| paths.helper),
            Some(HELPER.into())
        );
        assert_eq!(BundlePaths::from_helper(&executable), None);
    }

    #[test]
    fn ignores_a_binary_outside_any_bundle() {
        let executable = Path::new("/Users/someone/webcamcraft/target/release/webcamcraft");
        assert_eq!(BundlePaths::from_window(executable), None);
        assert_eq!(BundlePaths::from_helper(executable), None);
    }
}
