#[derive(Clone, Copy, Debug)]
pub(crate) struct BondBend {
    pub(crate) outer: usize,
    pub(crate) center: usize,
    pub(crate) other_outer: usize,
    pub(crate) rest_cosine: f64,
    pub(crate) linear: bool,
    pub(crate) stiffness: f64,
}
