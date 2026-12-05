use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct BoundingSphere {
    pub(crate) center: DVec3,
    pub(crate) radius: f64,
}
