use glam::Vec4;

use crate::spark_launch::SparkLaunch;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct PackedSparkLaunch {
    place_seconds: Vec4,
    velocity_kelvin: Vec4,
    traits: Vec4,
}

impl PackedSparkLaunch {
    const UNBORN_SECONDS: f32 = 1e9;

    pub(crate) fn of(launch: Option<&SparkLaunch>) -> Self {
        let Some(launch) = launch else {
            return Self {
                place_seconds: Vec4::new(0.0, 0.0, 0.0, Self::UNBORN_SECONDS),
                ..bytemuck::Zeroable::zeroed()
            };
        };

        Self {
            place_seconds: launch.place.as_vec3().extend(launch.seconds as f32),
            velocity_kelvin: launch.velocity.as_vec3().extend(launch.kelvin as f32),
            traits: Vec4::new(
                launch.drag_per_second as f32,
                launch.lift_angstrom_per_second_squared as f32,
                launch.cooling_seconds as f32,
                launch.width_pixels as f32,
            ),
        }
    }
}
