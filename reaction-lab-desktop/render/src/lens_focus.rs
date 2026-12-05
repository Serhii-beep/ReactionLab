#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LensFocus {
    pub(crate) focus_distance: f64,
    pub(crate) focus_range: f64,
    pub(crate) bokeh_scale: f64,
    pub(crate) vignette_deepening: f64,
}
