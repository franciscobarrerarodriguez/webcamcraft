#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ControlStyle {
    Choice(&'static [(i32, &'static str)]),
    Slider,
    Toggle,
}
