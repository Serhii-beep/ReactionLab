use crate::BondKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitBond {
    pub from: usize,
    pub to: usize,
    pub kind: BondKind,
}
