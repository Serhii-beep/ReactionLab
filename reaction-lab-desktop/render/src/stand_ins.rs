use crate::placed_atom::PlacedAtom;
use crate::placed_bond::PlacedBond;
use crate::placed_unit::PlacedUnit;

pub(crate) struct StandIns {
    pub(crate) atoms: Vec<PlacedAtom>,
    pub(crate) bonds: Vec<PlacedBond>,
    pub(crate) units: Vec<PlacedUnit>,
}

impl StandIns {
    pub(crate) fn empty() -> Self {
        Self { atoms: Vec::new(), bonds: Vec::new(), units: Vec::new() }
    }
}
