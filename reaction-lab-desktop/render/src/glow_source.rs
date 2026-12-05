use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct GlowSource {
    pub(crate) place: DVec3,
    pub(crate) radius: f64,
    pub(crate) radiance: [f64; 3],
}
