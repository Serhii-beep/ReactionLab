use glam::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BenchCameraPose {
    pub(crate) position: DVec3,
    pub(crate) target: DVec3,
}
