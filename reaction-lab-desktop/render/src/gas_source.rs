use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct GasSource {
    pub(crate) place: DVec3,
    pub(crate) radius: f64,
    pub(crate) target_kelvin: f64,
    pub(crate) heating_per_second: f64,
    pub(crate) vapor_per_second: f64,
    pub(crate) flame_per_second: f64,
    pub(crate) particles_per_second: f64,
}

impl GasSource {
    pub(crate) fn formed(place: DVec3, radius: f64) -> Self {
        Self {
            place,
            radius,
            target_kelvin: 0.0,
            heating_per_second: 0.0,
            vapor_per_second: 0.0,
            flame_per_second: 0.0,
            particles_per_second: 0.0,
        }
    }
}
