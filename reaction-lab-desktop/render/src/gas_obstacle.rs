use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct GasObstacle {
    pub(crate) place: DVec3,
    pub(crate) velocity: DVec3,
    pub(crate) radius: f64,
}
