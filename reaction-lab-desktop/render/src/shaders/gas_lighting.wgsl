@group(0) @binding(2) var scalars: texture_3d<f32>;
@group(0) @binding(3) var lighting_out: texture_storage_3d<rgba16float, write>;

const SHADOW_STEPS: i32 = 12;
const SHADOW_STEP_VOXELS: f32 = 2.5;
const GLOW_NEAR_VOXELS: f32 = 3.0;
const GLOW_FAR_VOXELS: f32 = 7.0;
const GLOW_NEAR_WEIGHT: f32 = 0.55;
const GLOW_FAR_WEIGHT: f32 = 0.3;

fn flame_front(voxel: vec3<i32>) -> f32 {
    return length(0.5 * vec3(
        fetch_voxel(scalars, voxel + vec3(1, 0, 0)).b - fetch_voxel(scalars, voxel - vec3(1, 0, 0)).b,
        fetch_voxel(scalars, voxel + vec3(0, 1, 0)).b - fetch_voxel(scalars, voxel - vec3(0, 1, 0)).b,
        fetch_voxel(scalars, voxel + vec3(0, 0, 1)).b - fetch_voxel(scalars, voxel - vec3(0, 0, 1)).b,
    ));
}

fn transmittance_toward(place: vec3<f32>, direction: vec3<f32>) -> f32 {
    var depth = 0.0;

    for (var step = 1; step <= SHADOW_STEPS; step++) {
        depth += scattering_of(sample_grid(scalars, place + direction * (f32(step) * SHADOW_STEP_VOXELS)));
    }

    return exp(-depth * SHADOW_STEP_VOXELS * settings.grid.z * settings.mist.w);
}

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let place = vec3<f32>(voxel) + 0.5;
    var directions = array(
        vec3(1.0, 0.0, 0.0),
        vec3(-1.0, 0.0, 0.0),
        vec3(0.0, 1.0, 0.0),
        vec3(0.0, -1.0, 0.0),
        vec3(0.0, 0.0, 1.0),
        vec3(0.0, 0.0, -1.0),
    );
    var glow = fetch_voxel(scalars, voxel).b;

    for (var direction = 0; direction < 6; direction++) {
        glow += GLOW_NEAR_WEIGHT * sample_grid(scalars, place + directions[direction] * GLOW_NEAR_VOXELS).b
            + GLOW_FAR_WEIGHT * sample_grid(scalars, place + directions[direction] * GLOW_FAR_VOXELS).b;
    }

    textureStore(lighting_out, voxel, vec4(
        transmittance_toward(place, settings.light.xyz),
        glow / 6.0,
        flame_front(voxel),
        transmittance_toward(place, vec3(0.0, 1.0, 0.0)),
    ));
}
