#[derive(Clone, Copy, Debug)]
pub(crate) struct MeasuredBond {
    pub(crate) bond: usize,
    pub(crate) from_recording_index: Option<usize>,
    pub(crate) to_recording_index: Option<usize>,
    pub(crate) rest_length: f64,
}
