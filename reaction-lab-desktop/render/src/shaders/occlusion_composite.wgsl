struct CompositeSettings {
    projection_inverse: mat4x4<f32>,
    resolution: vec4<f32>,
    color: vec4<f32>,
    intensity_falloff: vec4<f32>,
    fog_near_far: vec4<f32>,
}

override HALF_RESOLUTION: bool = false;

@group(0) @binding(0) var<uniform> settings: CompositeSettings;
@group(0) @binding(1) var scene_color: texture_2d<f32>;
@group(0) @binding(2) var scene_depth: texture_2d<f32>;
@group(0) @binding(3) var occlusion: texture_2d<f32>;
@group(0) @binding(4) var half_depth: texture_2d<f32>;
@group(0) @binding(5) var linear_sampler: sampler;
@group(0) @binding(6) var nearest_sampler: sampler;

fn upsampled_occlusion(depth: f32, coordinate: vec2<f32>, resolution: vec2<f32>) -> vec4<f32> {
    if depth == 1.0 {
        return vec4(1.0, 0.0, 0.0, 1.0);
    }

    let view = view_position(depth, coordinate, settings.projection_inverse);
    let normal = depth_normal(scene_depth, coordinate, resolution, settings.projection_inverse);
    let falloff = settings.intensity_falloff.y;
    var texel = vec4(0.0);
    var total_weight = 0.0;

    for (var x = -1.0; x <= 1.0; x += 1.0) {
        for (var y = -1.0; y <= 1.0; y += 1.0) {
            let half_texel = vec2<i32>(coordinate * resolution * 0.5 + vec2(x, y));
            let half_coordinate = vec2<f32>(half_texel) / (resolution * 0.5);
            let sample_depth = load_texel(half_depth, half_texel).x;
            let sample_info = load_texel(occlusion, half_texel);
            let sample_normal = sample_info.gba * 2.0 - 1.0;
            let sample_view = view_position(sample_depth, half_coordinate, settings.projection_inverse);
            let plane_distance = abs(dot(sample_view - view, normal));
            let weight = exp(-1.0 * plane_distance * (1.0 / falloff)) * max(dot(normal, sample_normal), 0.0);

            total_weight += weight;
            texel += sample_info * weight;
        }
    }

    if total_weight == 0.0 {
        return textureSampleLevel(occlusion, linear_sampler, flipped(coordinate), 0.0);
    }

    return texel / total_weight;
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let resolution = settings.resolution.xy;
    let coordinate = webgl_fragment(position, resolution) / resolution;
    let scene = textureSampleLevel(scene_color, linear_sampler, flipped(coordinate), 0.0);
    let depth = textureSampleLevel(scene_depth, nearest_sampler, flipped(coordinate), 0.0).x;
    var texel: vec4<f32>;

    if HALF_RESOLUTION {
        texel = upsampled_occlusion(depth, coordinate, resolution);
    } else {
        texel = textureSampleLevel(occlusion, linear_sampler, flipped(coordinate), 0.0);
    }

    let fog_depth = -view_position(depth, coordinate, settings.projection_inverse).z;
    let fog_factor = smoothstep(settings.fog_near_far.x, settings.fog_near_far.y, fog_depth);
    let occlusion_amount = mix(pow(texel.r, settings.intensity_falloff.x), 1.0, fog_factor);
    let occluded = settings.color.rgb * scene.rgb;

    return vec4(mix(scene.rgb, occluded, 1.0 - occlusion_amount), scene.a);
}
