#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HudPlacement {
    pub(crate) toolbar: Option<(f32, f32)>,
    pub(crate) caption: (f32, f32),
    pub(crate) visible: bool,
}
