#[derive(Clone, Copy, Debug)]
pub(crate) struct LatticeLock {
    pub(crate) bond: usize,
    pub(crate) flight_indices: [Option<usize>; 2],
}
