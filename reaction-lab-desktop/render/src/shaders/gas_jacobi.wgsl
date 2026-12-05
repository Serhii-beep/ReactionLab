@group(0) @binding(2) var pressure: texture_3d<f32>;
@group(0) @binding(3) var divergence: texture_3d<f32>;
@group(0) @binding(4) var pressure_out: texture_storage_3d<r32float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let center = textureLoad(pressure, voxel, 0).r;
    let sum = pressure_at(voxel - vec3(1, 0, 0), center) + pressure_at(voxel + vec3(1, 0, 0), center)
        + pressure_at(voxel - vec3(0, 1, 0), center) + pressure_at(voxel + vec3(0, 1, 0), center)
        + pressure_at(voxel - vec3(0, 0, 1), center) + pressure_at(voxel + vec3(0, 0, 1), center);

    textureStore(pressure_out, voxel, vec4((sum - textureLoad(divergence, voxel, 0).r) / 6.0, 0.0, 0.0, 0.0));
}
