use super::image_control_state::ImageControlState;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum ImageSettings {
    Loaded(Vec<ImageControlState>),
    Loading,
    #[default]
    NotLoaded,
    Unavailable(String),
}
