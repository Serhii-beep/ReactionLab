use glam::DVec3;

use crate::approach_arc::ApproachArc;
use crate::molecule::Molecule;

pub(crate) struct ApproachPath {
    pub(crate) molecule: Molecule,
    pub(crate) arc: ApproachArc,
    pub(crate) center_offset: DVec3,
}
