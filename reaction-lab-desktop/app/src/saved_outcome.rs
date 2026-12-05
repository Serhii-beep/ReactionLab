use crate::saved_molecule::SavedMolecule;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SavedOutcome {
    pub(crate) molecule: SavedMolecule,
    pub(crate) stored: bool,
}
