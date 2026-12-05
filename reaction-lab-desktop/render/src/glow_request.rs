use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct GlowRequest {
    pub(crate) origin: DVec3,
    pub(crate) side_angstrom: f64,
    pub(crate) visible_share: f64,
}
