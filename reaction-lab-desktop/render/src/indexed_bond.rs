use crate::BondKind;

#[derive(Clone, Copy, Debug)]
pub(crate) struct IndexedBond {
    pub(crate) first: usize,
    pub(crate) second: usize,
    pub(crate) kind: BondKind,
}
