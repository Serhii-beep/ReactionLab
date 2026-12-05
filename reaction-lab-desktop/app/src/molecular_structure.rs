use serde::Deserialize;

use crate::structure_atom::StructureAtom;
use crate::structure_bond::StructureBond;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct MolecularStructure {
    pub(crate) atoms: Vec<StructureAtom>,
    pub(crate) bonds: Vec<StructureBond>,
}
