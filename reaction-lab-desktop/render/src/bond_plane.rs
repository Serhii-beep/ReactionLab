use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct BondPlane {
    pub(crate) bond: usize,
    pub(crate) rest_axis: DVec3,
    pub(crate) rest_perpendicular: DVec3,
}
