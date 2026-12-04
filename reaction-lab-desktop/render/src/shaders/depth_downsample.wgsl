struct DownsampleSettings {
    projection_inverse: mat4x4<f32>,
    resolution: vec4<f32>,
}

struct DownsampledDepth {
    @location(0) depth: vec4<f32>,
    @location(1) normal: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: DownsampleSettings;
@group(0) @binding(1) var scene_depth: texture_2d<f32>;
@group(0) @binding(2) var nearest_sampler: sampler;

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> DownsampledDepth {
    let resolution = settings.resolution.xy;
    let half_resolution = settings.resolution.zw;
    let fragment = webgl_fragment(position, half_resolution);
    let pixel_size = vec2(1.0) / resolution;
    let corner = fragment / half_resolution - vec2(0.5) / resolution;
    var coordinates = array(
        corner,
        corner + vec2(pixel_size.x, 0.0),
        corner + vec2(0.0, pixel_size.y),
        corner + pixel_size,
    );
    var depths: array<f32, 4>;

    for (var index = 0; index < 4; index++) {
        depths[index] = textureSampleLevel(scene_depth, nearest_sampler, flipped(coordinates[index]), 0.0).x;
    }

    let nearest = min(min(depths[0], depths[1]), min(depths[2], depths[3]));
    let farthest = max(max(depths[0], depths[1]), max(depths[2], depths[3]));
    var target_depth = nearest;
    var chosen = 0;

    if (fragment.x + fragment.y) % 2.0 > 0.5 {
        target_depth = farthest;
    }

    for (var index = 0; index < 4; index++) {
        if depths[index] == target_depth {
            chosen = index;
            break;
        }
    }

    let normal = depth_normal(scene_depth, coordinates[chosen], resolution, settings.projection_inverse);

    return DownsampledDepth(vec4(depths[chosen], 0.0, 0.0, 1.0), vec4(normal, 0.0));
}
