struct SparkSettings {
    grid: vec4<f32>,
    timing: vec4<f32>,
    origin: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: SparkSettings;
@group(0) @binding(1) var field_sampler: sampler;
@group(0) @binding(2) var<storage, read> launches: array<SparkLaunch>;
@group(0) @binding(3) var<storage, read> states_in: array<SparkState>;
@group(0) @binding(4) var<storage, read_write> states_out: array<SparkState>;
@group(0) @binding(5) var air_velocity: texture_3d<f32>;
@group(0) @binding(6) var air_scalars: texture_3d<f32>;

const FLOOR_REST: f32 = 0.015;
const BOUNCE_KEEP: f32 = 0.3;
const SLIDE_KEEP: f32 = 0.55;

fn air_at(place: vec3<f32>) -> vec4<f32> {
    let voxel = (place - settings.origin.xyz) / settings.origin.w;
    let ambient_kelvin = settings.timing.w;

    if settings.timing.z < 0.5 || any(voxel < vec3(0.0)) || any(voxel > vec3(settings.grid.x)) {
        return vec4(0.0, 0.0, 0.0, ambient_kelvin);
    }

    let air = sample_grid(air_velocity, voxel);
    let scalars = sample_grid(air_scalars, voxel);

    return vec4(air.xyz * settings.origin.w, ambient_kelvin + scalars.r);
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let index = invocation.x;

    if index >= arrayLength(&launches) {
        return;
    }

    let launch = launches[index];
    let age = settings.timing.x - launch.place_seconds.w;

    if age < 0.0 || age > launch.traits.z * LIFE_PER_COOLING {
        states_out[index] = SparkState(vec4(launch.place_seconds.xyz, -1.0), vec4(launch.velocity_kelvin.xyz, 0.0));

        return;
    }

    var place = states_in[index].place;
    var motion = states_in[index].motion;
    var step_seconds = settings.timing.y;

    if place.w < 0.0 {
        place = vec4(launch.place_seconds.xyz, 0.0);
        motion = launch.velocity_kelvin;
        step_seconds = min(age, settings.timing.y);
    }

    let air = air_at(place.xyz);
    let carried = motion.xyz + (air.xyz - motion.xyz) * (1.0 - exp(-launch.traits.x * step_seconds));

    motion = vec4(carried, motion.w);
    motion.y += launch.traits.y * step_seconds;
    motion.w = air.w + (motion.w - air.w) * exp(-step_seconds / launch.traits.z);
    place = vec4(place.xyz + motion.xyz * step_seconds, place.w);

    if place.y < FLOOR_REST {
        place.y = FLOOR_REST;
        motion.y = abs(motion.y) * BOUNCE_KEEP;
        motion.x *= SLIDE_KEEP;
        motion.z *= SLIDE_KEEP;
    }

    states_out[index] = SparkState(vec4(place.xyz, age), motion);
}
