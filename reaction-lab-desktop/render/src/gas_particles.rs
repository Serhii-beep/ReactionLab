#[derive(Clone, Debug)]
pub(crate) struct GasParticles {
    pub(crate) atom_indices: Vec<usize>,
    pub(crate) albedo: [f64; 3],
    pub(crate) loading: f64,
}
