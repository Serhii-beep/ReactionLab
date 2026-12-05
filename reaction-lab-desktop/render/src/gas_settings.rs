use glam::{DVec3, Vec4};

use crate::gas_box::GasBox;
use crate::gas_obstacle::GasObstacle;
use crate::gas_source::GasSource;
use crate::lighting_rig::LightingRig;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct GasSettings {
    grid: Vec4,
    origin: Vec4,
    physics: Vec4,
    scalar_keep: Vec4,
    mist: Vec4,
    light: Vec4,
    flow: Vec4,
    look: Vec4,
    source_places: [Vec4; 40],
    source_feeds: [Vec4; 40],
    source_particles: [Vec4; 10],
    obstacle_places: [Vec4; 48],
    obstacle_velocities: [Vec4; 48],
}

impl GasSettings {
    pub(crate) const MAX_SOURCES: usize = 40;
    pub(crate) const MAX_OBSTACLES: usize = 48;
    pub(crate) const CONDENSATION_KELVIN: [f32; 2] = [373.0, 343.0];
    pub(crate) const MIST_EXTINCTION_PER_ANGSTROM: f32 = 1.5;
    const BUOYANCY_PER_KELVIN: f64 = 0.005;
    const BURST_PER_FLAME: f64 = 1.5;
    const VORTICITY: f32 = 1.8;
    const VELOCITY_KEEP_PER_SECOND: f32 = 0.8;
    const HEAT_KEEP_PER_SECOND: f32 = 0.03;
    const VAPOR_KEEP_PER_SECOND: f32 = 0.6;
    const FLAME_KEEP_PER_SECOND: f32 = 0.005;
    const SMALLEST_SOURCE_VOXELS: f64 = 0.75;
    const FIRST_STEP_SECONDS: f32 = 1.0 / 60.0;

    pub(crate) fn of(gas_box: &GasBox) -> Self {
        let voxel_size = gas_box.voxel_size;
        let flame_light = gas_box.look.flame_light();

        Self {
            grid: Vec4::new(gas_box.voxels_per_side as f32, Self::FIRST_STEP_SECONDS, voxel_size as f32, 0.0),
            origin: gas_box.origin.as_vec3().extend(0.0),
            physics: Vec4::new(
                (Self::BUOYANCY_PER_KELVIN / voxel_size) as f32,
                (gas_box.look.particle_sink_per_density() / voxel_size) as f32,
                (Self::BURST_PER_FLAME / voxel_size) as f32,
                Self::VORTICITY,
            ),
            scalar_keep: Vec4::new(
                Self::HEAT_KEEP_PER_SECOND,
                Self::VAPOR_KEEP_PER_SECOND,
                Self::FLAME_KEEP_PER_SECOND,
                gas_box.look.particle_keep_per_second() as f32,
            ),
            mist: Vec4::new(
                Self::CONDENSATION_KELVIN[0],
                Self::CONDENSATION_KELVIN[1],
                gas_box.ambient_kelvin as f32,
                Self::MIST_EXTINCTION_PER_ANGSTROM,
            ),
            light: LightingRig::key_direction().extend(Self::VELOCITY_KEEP_PER_SECOND),
            flow: Vec4::ZERO,
            look: Vec4::new(
                flame_light[0] as f32,
                flame_light[1] as f32,
                flame_light[2] as f32,
                gas_box.emissivity() as f32,
            ),
            ..bytemuck::Zeroable::zeroed()
        }
    }

    pub(crate) fn stepping(
        mut self,
        gas_box: &GasBox,
        step_seconds: f64,
        sources: &[GasSource],
        obstacles: &[GasObstacle],
        resets: [bool; 2],
    ) -> Self {
        let in_voxels = |world: DVec3| (world - gas_box.origin) * (1.0 / gas_box.voxel_size);
        let source_count = sources.len().min(Self::MAX_SOURCES);
        let obstacle_count = obstacles.len().min(Self::MAX_OBSTACLES);

        self.grid.y = step_seconds as f32;
        self.grid.w = source_count as f32;
        self.origin.w = obstacle_count as f32;
        self.flow = Vec4::new(Self::flag(resets[0]), Self::flag(resets[1]), 0.0, 0.0);

        for (index, source) in sources.iter().take(source_count).enumerate() {
            let place = in_voxels(source.place);
            let radius = (source.radius / gas_box.voxel_size).max(Self::SMALLEST_SOURCE_VOXELS);

            self.source_places[index] = Vec4::new(place.x as f32, place.y as f32, place.z as f32, radius as f32);
            self.source_feeds[index] = Vec4::new(
                source.target_kelvin as f32,
                source.heating_per_second as f32,
                source.vapor_per_second as f32,
                source.flame_per_second as f32,
            );
            self.source_particles[index / 4][index % 4] = source.particles_per_second as f32;
        }

        for (index, obstacle) in obstacles.iter().take(obstacle_count).enumerate() {
            let place = in_voxels(obstacle.place);
            let velocity = obstacle.velocity * (1.0 / gas_box.voxel_size);

            self.obstacle_places[index] = Vec4::new(
                place.x as f32,
                place.y as f32,
                place.z as f32,
                (obstacle.radius / gas_box.voxel_size) as f32,
            );
            self.obstacle_velocities[index] = velocity.as_vec3().extend(0.0);
        }

        self
    }

    pub(crate) fn resetting(mut self) -> Self {
        self.flow = Vec4::new(1.0, 1.0, 0.0, 0.0);

        self
    }

    fn flag(set: bool) -> f32 {
        if set { 1.0 } else { 0.0 }
    }
}
