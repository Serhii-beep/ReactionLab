use glam::DVec3;

use crate::glow_source::GlowSource;
use crate::luminance::luminance_of;

#[derive(Clone, Copy, Debug)]
pub(crate) struct WeightedGlow {
    pub(crate) place: DVec3,
    pub(crate) radius: f64,
    pub(crate) radiance_times_area: [f64; 3],
    pub(crate) weight: f64,
}

impl WeightedGlow {
    pub(crate) fn of(source: GlowSource) -> Self {
        let area = source.radius * source.radius;
        let radiance_times_area = source.radiance.map(|channel| channel * area);

        Self {
            place: source.place,
            radius: source.radius,
            radiance_times_area,
            weight: luminance_of(radiance_times_area),
        }
    }
}
