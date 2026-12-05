#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeavyAtomGraph {
    pub(crate) labels: Vec<String>,
    pub(crate) neighbors: Vec<Vec<usize>>,
    pub(crate) bond_count: usize,
}
