#[derive(Clone, Copy, Debug)]
pub(crate) struct PoseTiming {
    pub(crate) weight: f64,
    pub(crate) turn: f64,
    pub(crate) turn_rate: f64,
    pub(crate) hop: f64,
}
