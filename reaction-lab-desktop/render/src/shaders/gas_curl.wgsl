@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var curl_out: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let left = fetch_voxel(velocity, voxel - vec3(1, 0, 0)).xyz;
    let right = fetch_voxel(velocity, voxel + vec3(1, 0, 0)).xyz;
    let down = fetch_voxel(velocity, voxel - vec3(0, 1, 0)).xyz;
    let up = fetch_voxel(velocity, voxel + vec3(0, 1, 0)).xyz;
    let back = fetch_voxel(velocity, voxel - vec3(0, 0, 1)).xyz;
    let front = fetch_voxel(velocity, voxel + vec3(0, 0, 1)).xyz;
    let curl = vec3(
        (up.z - down.z) - (front.y - back.y),
        (front.x - back.x) - (right.z - left.z),
        (right.y - left.y) - (up.x - down.x),
    );

    textureStore(curl_out, voxel, vec4(0.5 * curl, 0.0));
}
