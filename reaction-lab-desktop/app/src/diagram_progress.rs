#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DiagramProgress {
    pub(crate) marker_left: f64,
    pub(crate) marker_top: f64,
    pub(crate) marker_guide_shown: bool,
    pub(crate) guide_bottom: f64,
}
