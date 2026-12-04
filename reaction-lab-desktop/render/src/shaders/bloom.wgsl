struct BloomSettings {
    resolution: vec4<f32>,
    threshold_smoothing: vec4<f32>,
    intensity_radius: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: BloomSettings;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var support: texture_2d<f32>;
@group(0) @binding(3) var linear_sampler: sampler;

const LUMINANCE_WEIGHTS = vec3(0.2126, 0.7152, 0.0722);
const WEIGHT_INNER = 0.125;
const WEIGHT_OUTER = 0.05556;

fn target_coordinate(position: vec4<f32>) -> vec2<f32> {
    return webgl_fragment(position, settings.resolution.xy) / settings.resolution.xy;
}

fn source_texel(coordinate: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(source, linear_sampler, flipped(coordinate), 0.0);
}

fn inside(coordinate: vec2<f32>) -> f32 {
    return f32(coordinate.x >= 0.0 && coordinate.x <= 1.0 && coordinate.y >= 0.0 && coordinate.y <= 1.0);
}

fn weighted_texel(coordinate: vec2<f32>, weight: f32) -> vec4<f32> {
    return weight * inside(coordinate) * source_texel(coordinate);
}

@fragment
fn luminance_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = source_texel(target_coordinate(position));
    let luminance = dot(LUMINANCE_WEIGHTS, texel.rgb);
    let threshold = settings.threshold_smoothing.x;

    return texel * smoothstep(threshold, threshold + settings.threshold_smoothing.y, luminance);
}

@fragment
fn downsample_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let coordinate = target_coordinate(position);
    let texel_size = settings.resolution.zw;
    var color = vec4(0.0);

    color += weighted_texel(coordinate + texel_size * vec2(-1.0, 1.0), WEIGHT_INNER);
    color += weighted_texel(coordinate + texel_size * vec2(1.0, 1.0), WEIGHT_INNER);
    color += weighted_texel(coordinate + texel_size * vec2(-1.0, -1.0), WEIGHT_INNER);
    color += weighted_texel(coordinate + texel_size * vec2(1.0, -1.0), WEIGHT_INNER);
    color += weighted_texel(coordinate + texel_size * vec2(-2.0, 2.0), WEIGHT_OUTER);
    color += weighted_texel(coordinate + texel_size * vec2(0.0, 2.0), WEIGHT_OUTER);
    color += weighted_texel(coordinate + texel_size * vec2(2.0, 2.0), WEIGHT_OUTER);
    color += weighted_texel(coordinate + texel_size * vec2(-2.0, 0.0), WEIGHT_OUTER);
    color += weighted_texel(coordinate + texel_size * vec2(2.0, 0.0), WEIGHT_OUTER);
    color += weighted_texel(coordinate + texel_size * vec2(-2.0, -2.0), WEIGHT_OUTER);
    color += weighted_texel(coordinate + texel_size * vec2(0.0, -2.0), WEIGHT_OUTER);
    color += weighted_texel(coordinate + texel_size * vec2(2.0, -2.0), WEIGHT_OUTER);

    return color + WEIGHT_OUTER * source_texel(coordinate);
}

@fragment
fn upsample_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let coordinate = target_coordinate(position);
    let texel_size = settings.resolution.zw;
    var color = vec4(0.0);

    color += source_texel(coordinate + texel_size * vec2(-1.0, 1.0)) * 0.0625;
    color += source_texel(coordinate + texel_size * vec2(0.0, 1.0)) * 0.125;
    color += source_texel(coordinate + texel_size * vec2(1.0, 1.0)) * 0.0625;
    color += source_texel(coordinate + texel_size * vec2(-1.0, 0.0)) * 0.125;
    color += source_texel(coordinate) * 0.25;
    color += source_texel(coordinate + texel_size * vec2(1.0, 0.0)) * 0.125;
    color += source_texel(coordinate + texel_size * vec2(-1.0, -1.0)) * 0.0625;
    color += source_texel(coordinate + texel_size * vec2(0.0, -1.0)) * 0.125;
    color += source_texel(coordinate + texel_size * vec2(1.0, -1.0)) * 0.0625;

    let base = textureSampleLevel(support, linear_sampler, flipped(coordinate), 0.0);

    return mix(base, color, settings.intensity_radius.y);
}

@fragment
fn blend_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let coordinate = target_coordinate(position);
    let scene = textureLoad(support, vec2<i32>(position.xy), 0);
    let bloom = source_texel(coordinate) * settings.intensity_radius.x;
    let screened = scene.rgb + bloom.rgb - min(scene.rgb * bloom.rgb, vec3(1.0));
    let blended = vec4(screened, max(scene.a, bloom.a));

    return vec4(blended.rgb, clamp(blended.a, 0.0, 1.0));
}
