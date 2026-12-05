use crate::molecule_sketch::MoleculeSketch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SketchRevision {
    pub(crate) sketch: MoleculeSketch,
    pub(crate) lineage: u64,
}
