use serde::{Deserialize, Serialize};

use crate::molecule_sketch::MoleculeSketch;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedMolecule {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) hill_formula: String,
    pub(crate) grams_per_mole: Option<f64>,
    pub(crate) sketch: MoleculeSketch,
    pub(crate) positions_angstroms: Vec<f64>,
    pub(crate) saved_at: String,
}

impl SavedMolecule {
    pub(crate) fn is_valid(&self) -> bool {
        self.sketch.is_valid() && self.positions_angstroms.len() == 3 * self.sketch.atoms.len()
    }
}
