@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var velocity_out: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let place = vec3<f32>(voxel) + 0.5;
    let step_seconds = settings.grid.y;
    let current = fetch_voxel(velocity, voxel).xyz;
    let middle = place - 0.5 * step_seconds * current;
    let back = place - step_seconds * sample_grid(velocity, middle).xyz;
    let kept = pow(settings.light.w, step_seconds);

    textureStore(velocity_out, voxel, vec4(sample_grid(velocity, back).xyz * kept, 0.0));
}
