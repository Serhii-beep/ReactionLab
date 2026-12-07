use serde::Deserialize;

use crate::atom_description::AtomDescription;
use crate::bond_description::BondDescription;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UncheckedUnitDescription {
    pub(crate) id: String,
    pub(crate) substance_id: String,
    pub(crate) atoms: Vec<AtomDescription>,
    pub(crate) bonds: Vec<BondDescription>,
    pub(crate) crystallite: bool,
}
