#[derive(Clone, Copy, Debug)]
pub(crate) struct PairingScore {
    pub(crate) surviving_bonds: usize,
    pub(crate) travel_squared: f64,
}
