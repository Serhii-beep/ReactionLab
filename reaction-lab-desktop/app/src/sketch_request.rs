use serde::Serialize;

use crate::molecule_sketch::MoleculeSketch;
use crate::sketch_atom_entry::SketchAtomEntry;
use crate::sketch_bond::SketchBond;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub(crate) struct SketchRequest {
    pub(crate) atoms: Vec<SketchAtomEntry>,
    pub(crate) bonds: Vec<SketchBond>,
}

impl SketchRequest {
    pub(crate) fn of(sketch: &MoleculeSketch) -> Self {
        Self {
            atoms: sketch
                .atoms
                .iter()
                .map(|atom| SketchAtomEntry { symbol: atom.symbol.clone(), formal_charge: atom.formal_charge })
                .collect(),
            bonds: sketch.bonds.clone(),
        }
    }
}
