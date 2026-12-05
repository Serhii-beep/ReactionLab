@group(0) @binding(2) var velocity: texture_3d<f32>;
@group(0) @binding(3) var scalars: texture_3d<f32>;
@group(0) @binding(4) var estimate: texture_3d<f32>;
@group(0) @binding(5) var scalars_out: texture_storage_3d<rgba16float, write>;

const EDGE_SHARE: f32 = 0.35;
const EDGE_KEEP_PER_SECOND: f32 = 0.02;

fn corrected(place: vec3<f32>, voxel: vec3<i32>) -> vec4<f32> {
    let step_seconds = settings.grid.y;
    let back = backtrace(place, step_seconds);
    let start = fetch_voxel(velocity, voxel);
    let halfway = sample_grid(velocity, place + 0.5 * step_seconds * start.xyz);
    let ahead = place + step_seconds * halfway.xyz;
    let estimated = fetch_voxel(estimate, voxel);
    let current = fetch_voxel(scalars, voxel);
    let estimated_ahead = sample_grid(estimate, ahead);
    let value = estimated + 0.5 * (current - estimated_ahead);
    let cell = vec3<i32>(floor(back - 0.5));
    var lowest = fetch_voxel(scalars, cell);
    var highest = lowest;

    for (var corner = 1; corner < 8; corner++) {
        let neighbor = fetch_voxel(scalars, cell + vec3(corner & 1, (corner >> 1u) & 1, corner >> 2u));

        lowest = min(lowest, neighbor);
        highest = max(highest, neighbor);
    }

    return clamp(value, lowest, highest);
}

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) invocation: vec3<u32>) {
    let voxel = vec3<i32>(invocation);
    let place = vec3<f32>(voxel) + 0.5;
    let step_seconds = settings.grid.y;
    let edge_keep = mix(
        EDGE_KEEP_PER_SECOND,
        1.0,
        smoothstep(0.0, EDGE_SHARE * settings.grid.x, distance_to_walls(place)),
    );
    var value = corrected(place, voxel) * pow(settings.scalar_keep, vec4(step_seconds));

    value *= pow(edge_keep, step_seconds);

    for (var index = 0; index < i32(settings.grid.w); index++) {
        let offset = place - settings.source_places[index].xyz;
        let radius = settings.source_places[index].w;
        let weight = exp(-dot(offset, offset) / (radius * radius));
        let feed = settings.source_feeds[index];

        value.r += step_seconds * weight * feed.y * max(feed.x - value.r, 0.0);
        value.g += step_seconds * weight * feed.z;
        value.b += step_seconds * weight * feed.w;
        value.a += step_seconds * weight * settings.source_particles[index / 4][index % 4];
    }

    textureStore(scalars_out, voxel, max(value, vec4(0.0)));
}
