#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Connection {
    Connected { model: &'static str },
    Failed(String),
    Searching,
}
