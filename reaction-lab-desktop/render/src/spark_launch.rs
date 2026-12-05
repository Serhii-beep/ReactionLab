use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct SparkLaunch {
    pub(crate) seconds: f64,
    pub(crate) place: DVec3,
    pub(crate) velocity: DVec3,
    pub(crate) kelvin: f64,
    pub(crate) drag_per_second: f64,
    pub(crate) lift_angstrom_per_second_squared: f64,
    pub(crate) cooling_seconds: f64,
    pub(crate) width_pixels: f64,
}

impl SparkLaunch {
    pub(crate) const SLOTS: usize = 64 * 64;
    pub(crate) const LIFE_PER_COOLING: f64 = 4.0;
}
