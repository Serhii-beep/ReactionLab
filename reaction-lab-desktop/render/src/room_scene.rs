use glam::{DMat4, DQuat, DVec3, Vec4};

use crate::room_object::RoomObject;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct RoomScene {
    light_position: Vec4,
    objects: [RoomObject; 13],
}

impl RoomScene {
    const OFFSET: DVec3 = DVec3::new(0.0, -3.5, 0.0);
    const LIGHT_POSITION: DVec3 = DVec3::new(0.418, 16.199, 0.300);

    pub(crate) fn new() -> Self {
        let lit = |position: [f64; 3], turn_about_y: f64, scale: [f64; 3]| {
            Self::object(position, turn_about_y, scale, 0.0, false)
        };
        let glowing =
            |position: [f64; 3], scale: [f64; 3], emission: f32| Self::object(position, 0.0, scale, emission, false);

        Self {
            light_position: (Self::OFFSET + Self::LIGHT_POSITION).as_vec3().extend(1.0),
            objects: [
                Self::object([-0.757, 13.219, 0.717], 0.0, [31.713, 28.305, 28.591], 0.0, true),
                lit([-10.906, 2.009, 1.846], -0.195, [2.328, 7.905, 4.651]),
                lit([-5.607, -0.754, -0.758], 0.994, [1.970, 1.534, 3.955]),
                lit([6.167, 0.857, 7.803], 0.561, [3.927, 6.285, 3.687]),
                lit([-2.017, 0.018, 6.124], 0.333, [2.002, 4.566, 2.064]),
                lit([2.291, -0.756, -2.621], -0.286, [1.546, 1.552, 1.496]),
                lit([-2.193, -0.369, -5.547], 0.516, [3.875, 3.487, 2.986]),
                glowing([-16.116, 14.37, 8.208], [0.1, 2.428, 2.739], 50.0),
                glowing([-16.109, 18.021, -8.207], [0.1, 2.425, 2.751], 50.0),
                glowing([14.904, 12.198, -1.832], [0.15, 4.265, 6.331], 17.0),
                glowing([-0.462, 8.89, 14.520], [4.38, 5.441, 0.088], 43.0),
                glowing([3.235, 11.486, -12.541], [2.5, 2.0, 0.1], 20.0),
                glowing([0.0, 20.0, 0.0], [1.0, 0.1, 1.0], 100.0),
            ],
        }
    }

    pub(crate) fn object_count(&self) -> u32 {
        self.objects.len() as u32
    }

    fn object(position: [f64; 3], turn_about_y: f64, scale: [f64; 3], emission: f32, inside_out: bool) -> RoomObject {
        let placement = DMat4::from_scale_rotation_translation(
            DVec3::from(scale),
            DQuat::from_rotation_y(turn_about_y),
            DVec3::from(position),
        );

        RoomObject::new(DMat4::from_translation(Self::OFFSET) * placement, emission, inside_out)
    }
}
