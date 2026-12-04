struct OcclusionSettings {
    projection: mat4x4<f32>,
    projection_inverse: mat4x4<f32>,
    resolution: vec4<f32>,
    radius_falloff: vec4<f32>,
    near_far: vec4<f32>,
}

override SAMPLE_COUNT: u32 = 16u;
override HALF_RESOLUTION: bool = false;

@group(0) @binding(0) var<uniform> settings: OcclusionSettings;
@group(0) @binding(1) var<uniform> samples: array<vec4<f32>, 64>;
@group(0) @binding(2) var scene_depth: texture_2d<f32>;
@group(0) @binding(3) var scene_normal: texture_2d<f32>;
@group(0) @binding(4) var blue_noise: texture_2d<f32>;
@group(0) @binding(5) var nearest_sampler: sampler;

fn rotation_z(angle: f32) -> mat3x3<f32> {
    let c = cos(angle);
    let s = sin(angle);

    return mat3x3(c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let resolution = settings.resolution.xy;
    let fragment = webgl_fragment(position, resolution);
    let coordinate = fragment / resolution;
    let depth = textureSampleLevel(scene_depth, nearest_sampler, flipped(coordinate), 0.0).x;

    if depth == 1.0 {
        return vec4(1.0);
    }

    let view = view_position(depth, coordinate, settings.projection_inverse);
    var normal: vec3<f32>;

    if HALF_RESOLUTION {
        normal = textureSampleLevel(scene_normal, nearest_sampler, flipped(coordinate), 0.0).rgb;
    } else {
        normal = depth_normal(scene_depth, coordinate, resolution, settings.projection_inverse);
    }

    let noise = fract(textureLoad(blue_noise, vec2<i32>(fragment) % vec2(128), 0).rg);
    var helper = vec3(0.0, 1.0, 0.0);

    if dot(helper, normal) > 0.99 {
        helper = vec3(1.0, 0.0, 0.0);
    }

    let tangent = normalize(cross(helper, normal));
    let bitangent = cross(normal, tangent);
    let basis = mat3x3(tangent, bitangent, normal) * rotation_z(noise.r * 3.1415962 * 2.0);
    let radius = settings.radius_falloff.x;
    let falloff = radius * settings.radius_falloff.y * 0.2;
    let near = settings.near_far.x;
    let far = settings.near_far.y;
    let far_times_near = far * near;
    let far_minus_near = far - near;
    var occluded = 0.0;
    var total_weight = 0.0;
    var offset_move = noise.g;

    for (var index = 0u; index < SAMPLE_COUNT; index++) {
        let direction = basis * samples[index].xyz;
        let move_amount = fract(offset_move);

        offset_move += 1.0 / f32(SAMPLE_COUNT);

        let sample_position = view + radius * move_amount * direction;
        var offset = settings.projection * vec4(sample_position, 1.0);

        offset = vec4(offset.xyz / offset.w, offset.w);
        offset = vec4(offset.xy * 0.5 + 0.5, offset.z * 0.5 + 0.5, offset.w);

        if all(offset.xyz * (1.0 - offset.xyz) > vec3(0.0)) {
            let sample_depth = textureSampleLevel(scene_depth, nearest_sampler, flipped(offset.xy), 0.0).x;
            let sample_distance = far_times_near / (far - sample_depth * far_minus_near);
            let view_distance = far_times_near / (far - offset.z * far_minus_near);
            let range_check = smoothstep(0.0, 1.0, falloff / abs(sample_distance - view_distance));
            let difference = fragment - floor(offset.xy * resolution);

            occluded += range_check * f32(sample_distance != view_distance) * f32(sample_depth != depth)
                * step(sample_distance, view_distance) * step(1.0, dot(difference, difference));
            total_weight += 1.0;
        }
    }

    let weight = select(total_weight, 1.0, total_weight == 0.0);
    let occlusion = clamp(1.0 - occluded / weight, 0.0, 1.0);

    return vec4(occlusion, 0.5 + 0.5 * normal);
}
