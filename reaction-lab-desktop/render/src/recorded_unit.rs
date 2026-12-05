use glam::DVec3;

use crate::bond_plane::BondPlane;
use crate::recorded_atom::RecordedAtom;
use crate::riding_atom::RidingAtom;
use crate::unit_turns::UnitTurns;

pub(crate) struct RecordedUnit {
    pub(crate) unit_index: usize,
    pub(crate) recorded: Vec<RecordedAtom>,
    pub(crate) riding: Vec<RidingAtom>,
    pub(crate) recorded_rest_centroid: DVec3,
    pub(crate) bond_planes: Vec<BondPlane>,
    pub(crate) turns: Option<UnitTurns>,
}
