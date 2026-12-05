use std::f64::consts::PI;

use reaction_lab_render::glam::DVec3;

pub(crate) struct RingLayout;

impl RingLayout {
    const RING_SPREAD: f64 = 1.85;

    pub(crate) fn positions(radii: &[f64]) -> Vec<DVec3> {
        let count = radii.len();

        if count <= 1 {
            return vec![DVec3::ZERO; count];
        }

        let mean = radii.iter().fold(0.0, |sum, radius| sum + radius) / count as f64;
        let ring = (if count == 2 { mean } else { mean / (PI / count as f64).sin() }) * Self::RING_SPREAD;

        (0..count)
            .map(|index| {
                let angle = (index as f64 / count as f64) * PI * 2.0;

                DVec3::new(angle.cos() * ring, angle.sin() * ring, 0.0)
            })
            .collect()
    }
}
