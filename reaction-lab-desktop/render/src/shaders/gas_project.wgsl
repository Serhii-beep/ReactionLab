@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var pressure: texture_3d<f32>;
@group(0) @binding(4) var velocity_out: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let place = vec3<f32>(voxel) + 0.5;
    let center = textureLoad(pressure, voxel, 0).r;
    let gradient = 0.5 * vec3(
        pressure_at(voxel + vec3(1, 0, 0), center) - pressure_at(voxel - vec3(1, 0, 0), center),
        pressure_at(voxel + vec3(0, 1, 0), center) - pressure_at(voxel - vec3(0, 1, 0), center),
        pressure_at(voxel + vec3(0, 0, 1), center) - pressure_at(voxel - vec3(0, 0, 1), center),
    );
    var flow = obstacle_velocity(place, fetch_voxel(velocity, voxel).xyz - gradient);

    if voxel.y == 0 {
        flow.y = max(flow.y, 0.0);
    }

    textureStore(velocity_out, voxel, vec4(flow, 0.0));
}
