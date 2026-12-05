use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CarriedBond {
    pub(crate) bond: usize,
    pub(crate) rest_side: DVec3,
}
