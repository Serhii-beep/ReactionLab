use serde::Deserialize;

use crate::bond_type::BondType;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StructureBond {
    pub(crate) from_atom_index: usize,
    pub(crate) to_atom_index: usize,
    #[serde(rename = "type")]
    pub(crate) bond_type: BondType,
}
