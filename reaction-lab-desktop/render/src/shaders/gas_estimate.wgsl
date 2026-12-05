@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var scalars: texture_3d<f32>;
@group(0) @binding(4) var estimate_out: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let place = vec3<f32>(voxel) + 0.5;

    textureStore(estimate_out, voxel, sample_grid(scalars, backtrace(place, settings.grid.y)));
}
