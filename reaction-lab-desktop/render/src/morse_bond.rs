#[derive(Clone, Copy, Debug)]
pub(crate) struct MorseBond {
    pub(crate) first: usize,
    pub(crate) second: usize,
    pub(crate) dissociation: f64,
    pub(crate) rest_length: f64,
    pub(crate) steepness: f64,
}
