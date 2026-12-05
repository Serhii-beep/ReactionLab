use crate::molecule_sketch::MoleculeSketch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MatchQuery {
    pub(crate) hill: String,
    pub(crate) sketch: MoleculeSketch,
}
