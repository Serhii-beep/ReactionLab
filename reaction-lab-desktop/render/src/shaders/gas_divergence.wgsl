@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var divergence_out: texture_storage_3d<r32float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let center = fetch_voxel(velocity, voxel).xyz;
    let left = fetch_voxel(velocity, voxel - vec3(1, 0, 0)).x;
    let right = fetch_voxel(velocity, voxel + vec3(1, 0, 0)).x;
    var down = -center.y;
    let up = fetch_voxel(velocity, voxel + vec3(0, 1, 0)).y;
    let back = fetch_voxel(velocity, voxel - vec3(0, 0, 1)).z;
    let front = fetch_voxel(velocity, voxel + vec3(0, 0, 1)).z;

    if voxel.y != 0 {
        down = fetch_voxel(velocity, voxel - vec3(0, 1, 0)).y;
    }

    textureStore(divergence_out, voxel, vec4(0.5 * ((right - left) + (up - down) + (front - back)), 0.0, 0.0, 0.0));
}
