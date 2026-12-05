use crate::{UnitAtom, UnitBond};

#[derive(Clone, Debug)]
pub struct LayoutUnit {
    pub id: String,
    pub substance_id: String,
    pub atoms: Vec<UnitAtom>,
    pub bonds: Vec<UnitBond>,
    pub crystallite: bool,
}
