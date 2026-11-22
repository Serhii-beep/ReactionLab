use std::f64::consts::PI;

use glam::DVec3;

#[derive(Clone, Copy)]
pub(crate) struct Spherical {
    pub(crate) radius: f64,
    pub(crate) phi: f64,
    pub(crate) theta: f64,
}

impl Spherical {
    const POLAR_SAFETY_MARGIN: f64 = 0.000001;

    pub(crate) fn from_offset(offset: DVec3) -> Self {
        let radius = (offset.x * offset.x + offset.y * offset.y + offset.z * offset.z).sqrt();

        if radius == 0.0 {
            return Self { radius, phi: 0.0, theta: 0.0 };
        }

        Self { radius, phi: (offset.y / radius).clamp(-1.0, 1.0).acos(), theta: offset.x.atan2(offset.z) }
    }

    pub(crate) fn offset(&self) -> DVec3 {
        let sin_phi_radius = self.phi.sin() * self.radius;

        DVec3::new(sin_phi_radius * self.theta.sin(), self.phi.cos() * self.radius, sin_phi_radius * self.theta.cos())
    }

    pub(crate) fn make_safe(&mut self) {
        self.phi = self.phi.clamp(Self::POLAR_SAFETY_MARGIN, PI - Self::POLAR_SAFETY_MARGIN);
    }
}
