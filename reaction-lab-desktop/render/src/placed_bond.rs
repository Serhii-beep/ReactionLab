use glam::DVec3;

use crate::BondKind;

pub(crate) struct PlacedBond {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) kind: BondKind,
    pub(crate) side_point: DVec3,
}
