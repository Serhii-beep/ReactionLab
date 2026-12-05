use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedSphere {
    pub(crate) offset: DVec3,
    pub(crate) radius: f64,
}
