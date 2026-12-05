use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct SpringPull {
    pub(crate) omega: f64,
    pub(crate) damping: f64,
    pub(crate) weight: f64,
    pub(crate) drift: DVec3,
    pub(crate) min_pulled_mass: f64,
}
