use reaction_lab_render::glam::DVec3;

use crate::ion_count::IonCount;
use crate::ion_role::IonRole;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LatticeIon {
    pub(crate) ion: IonCount,
    pub(crate) role: IonRole,
    pub(crate) position: DVec3,
}
