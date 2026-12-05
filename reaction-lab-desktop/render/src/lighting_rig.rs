use glam::dcamera::rh::view::look_at_mat4;
use glam::{DMat4, DVec3, Vec3};

pub(crate) struct LightingRig;

impl LightingRig {
    const KEY_POSITION: DVec3 = DVec3::new(8.0, 14.0, 10.0);
    const RIM_POSITION: DVec3 = DVec3::new(-10.0, 8.0, -12.0);

    pub(crate) fn key_direction() -> Vec3 {
        Self::KEY_POSITION.normalize().as_vec3()
    }

    pub(crate) fn rim_direction() -> Vec3 {
        Self::RIM_POSITION.normalize().as_vec3()
    }

    pub(crate) fn key_view() -> DMat4 {
        look_at_mat4(Self::KEY_POSITION, DVec3::ZERO, DVec3::Y)
    }
}
