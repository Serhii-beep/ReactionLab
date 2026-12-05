#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HoleSet {
    Octahedral,
    OctahedralLayers,
    Tetrahedral,
    TetrahedralAlternate,
    Cubic,
}
