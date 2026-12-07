use reaction_lab_render::UnitBond;
use serde::Deserialize;

use crate::bond_kind_name::BondKindName;

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct BondDescription {
    from: usize,
    to: usize,
    kind: BondKindName,
}

impl BondDescription {
    pub(crate) fn joins_atoms_below(&self, atom_count: usize) -> bool {
        self.from < atom_count && self.to < atom_count
    }
}

impl From<BondDescription> for UnitBond {
    fn from(bond: BondDescription) -> Self {
        Self { from: bond.from, to: bond.to, kind: bond.kind.into() }
    }
}
