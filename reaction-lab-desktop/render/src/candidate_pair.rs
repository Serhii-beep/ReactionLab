#[derive(Clone, Copy, Debug)]
pub(crate) struct CandidatePair {
    pub(crate) reactant: usize,
    pub(crate) product: usize,
    pub(crate) distance_squared: f64,
}
