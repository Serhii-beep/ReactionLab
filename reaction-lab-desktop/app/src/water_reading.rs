#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WaterReading {
    pub(crate) celsius: f64,
    pub(crate) boiling: bool,
    pub(crate) freezing: bool,
}
