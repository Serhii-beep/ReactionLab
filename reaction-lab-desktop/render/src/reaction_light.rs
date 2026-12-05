use glam::{DVec3, Vec4};

#[derive(Clone, Copy, Debug)]
pub(crate) struct ReactionLight {
    pub(crate) sphere: DVec3,
    pub(crate) radius: f64,
    pub(crate) radiance: [f64; 3],
}

impl ReactionLight {
    pub(crate) fn sphere_vector(&self) -> Vec4 {
        Vec4::new(self.sphere.x as f32, self.sphere.y as f32, self.sphere.z as f32, self.radius as f32)
    }

    pub(crate) fn radiance_vector(&self) -> Vec4 {
        Vec4::new(self.radiance[0] as f32, self.radiance[1] as f32, self.radiance[2] as f32, 0.0)
    }
}
