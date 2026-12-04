struct DenoiseSettings {
    projection_inverse: mat4x4<f32>,
    resolution: vec4<f32>,
    radius_falloff: vec4<f32>,
    pass_index: vec4<f32>,
}

override SAMPLE_COUNT: u32 = 8u;

@group(0) @binding(0) var<uniform> settings: DenoiseSettings;
@group(0) @binding(1) var<uniform> disk: array<vec4<f32>, 16>;
@group(0) @binding(2) var occlusion: texture_2d<f32>;
@group(0) @binding(3) var scene_depth: texture_2d<f32>;
@group(0) @binding(4) var blue_noise: texture_2d<f32>;
@group(0) @binding(5) var linear_sampler: sampler;
@group(0) @binding(6) var nearest_sampler: sampler;

const PI2 = 6.283185307179586;

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let resolution = settings.resolution.xy;
    let fragment = webgl_fragment(position, resolution);
    let coordinate = fragment / resolution;
    let texel_size = vec2(1.0 / resolution.x, 1.0 / resolution.y);
    let data = textureSampleLevel(occlusion, linear_sampler, flipped(coordinate), 0.0);
    let normal = data.gba * 2.0 - 1.0;
    let depth = textureSampleLevel(scene_depth, nearest_sampler, flipped(coordinate), 0.0).x;

    if depth == 1.0 {
        return data;
    }

    let view = view_position(depth, coordinate, settings.projection_inverse);
    let noise = textureLoad(blue_noise, vec2<i32>(fragment) % vec2(128), 0);
    let angle = select(noise.z, noise.w, settings.pass_index.x == 0.0) * PI2;
    let rotation = mat2x2(cos(angle), -sin(angle), sin(angle), cos(angle));
    let radius = settings.radius_falloff.x;
    let inverse_distance = 1.0 / (settings.radius_falloff.y * settings.radius_falloff.z * 0.2);
    var occluded = data.r;
    var count = 1.0;

    for (var index = 0u; index < SAMPLE_COUNT; index++) {
        let offset = (rotation * disk[index].xy) * texel_size * radius;
        let sample_coordinate = coordinate + offset;
        let sample_data = textureSampleLevel(occlusion, linear_sampler, flipped(sample_coordinate), 0.0);
        let sample_normal = sample_data.gba * 2.0 - 1.0;
        let sample_depth = textureSampleLevel(scene_depth, nearest_sampler, flipped(sample_coordinate), 0.0).x;
        let sample_view = view_position(sample_depth, sample_coordinate, settings.projection_inverse);
        let plane_distance = abs(dot(sample_view - view, normal));
        let range_check = f32(sample_depth != 1.0) * exp(-1.0 * plane_distance * inverse_distance)
            * max(dot(normal, sample_normal), 0.0);

        occluded += sample_data.r * range_check;
        count += range_check;
    }

    if count > 0.0 {
        occluded /= count;
    }

    occluded = clamp(occluded, 0.0, 1.0);

    if occluded == 0.0 {
        occluded = 1.0;
    }

    return vec4(occluded, 0.5 + 0.5 * normal);
}
