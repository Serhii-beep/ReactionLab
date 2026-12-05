@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var curl: texture_3d<f32>;
@group(0) @binding(4) var scalars: texture_3d<f32>;
@group(0) @binding(5) var velocity_out: texture_storage_3d<rgba16float, write>;

fn confinement(voxel: vec3<i32>) -> vec3<f32> {
    let left = length(fetch_voxel(curl, voxel - vec3(1, 0, 0)).xyz);
    let right = length(fetch_voxel(curl, voxel + vec3(1, 0, 0)).xyz);
    let down = length(fetch_voxel(curl, voxel - vec3(0, 1, 0)).xyz);
    let up = length(fetch_voxel(curl, voxel + vec3(0, 1, 0)).xyz);
    let back = length(fetch_voxel(curl, voxel - vec3(0, 0, 1)).xyz);
    let front = length(fetch_voxel(curl, voxel + vec3(0, 0, 1)).xyz);
    let gradient = 0.5 * vec3(right - left, up - down, front - back);
    let gradient_length = length(gradient);

    if gradient_length > 1e-5 {
        return cross(gradient / gradient_length, fetch_voxel(curl, voxel).xyz);
    }

    return vec3(0.0);
}

fn bursts(place: vec3<f32>) -> vec3<f32> {
    var push = vec3(0.0);

    for (var index = 0; index < i32(settings.grid.w); index++) {
        let offset = place - settings.source_places[index].xyz;
        let radius = settings.source_places[index].w;
        let distance = length(offset);
        var outward = vec3(0.0, 1.0, 0.0);

        if distance > 1e-4 {
            outward = offset / distance;
        }

        push += exp(-distance * distance / (radius * radius)) * settings.physics.z * settings.source_feeds[index].w
            * outward;
    }

    return push;
}

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let place = vec3<f32>(voxel) + 0.5;
    let step_seconds = settings.grid.y;
    let scalars_value = fetch_voxel(scalars, voxel);
    var flow = fetch_voxel(velocity, voxel).xyz;

    flow.y += step_seconds * (settings.physics.x * scalars_value.r - settings.physics.y * scalars_value.a);
    flow += step_seconds * (settings.physics.w * confinement(voxel) + bursts(place));
    flow = obstacle_velocity(place, flow);

    if voxel.y == 0 {
        flow.y = max(flow.y, 0.0);
    }

    textureStore(velocity_out, voxel, vec4(flow, 0.0));
}
