#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SliderSetting {
    pub(crate) value: f64,
    pub(crate) minimum: f64,
    pub(crate) maximum: f64,
    pub(crate) step: f64,
}
