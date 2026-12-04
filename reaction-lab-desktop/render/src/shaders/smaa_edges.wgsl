struct SmaaSettings {
    resolution: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: SmaaSettings;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;

const THRESHOLD = vec2(0.1);
const LOCAL_CONTRAST_ADAPTATION = 2.0;

fn color_at(coordinate: vec2<f32>, offset: vec2<f32>) -> vec3<f32> {
    let texel_size = 1.0 / settings.resolution.xy;

    return textureSampleLevel(scene, linear_sampler, flipped(coordinate + texel_size * offset), 0.0).rgb;
}

fn largest_change(first: vec3<f32>, second: vec3<f32>) -> f32 {
    let change = abs(first - second);

    return max(max(change.r, change.g), change.b);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let coordinate = webgl_fragment(position, settings.resolution.xy) / settings.resolution.xy;
    let center = color_at(coordinate, vec2(0.0));
    let left = color_at(coordinate, vec2(-1.0, 0.0));
    let top = color_at(coordinate, vec2(0.0, -1.0));
    let change = vec2(largest_change(center, left), largest_change(center, top));
    var edges = step(THRESHOLD, change);

    if dot(edges, vec2(1.0)) == 0.0 {
        discard;
    }

    let right = largest_change(center, color_at(coordinate, vec2(1.0, 0.0)));
    let bottom = largest_change(center, color_at(coordinate, vec2(0.0, 1.0)));
    var largest = max(change, vec2(right, bottom));
    let left_left = largest_change(center, color_at(coordinate, vec2(-2.0, 0.0)));
    let top_top = largest_change(center, color_at(coordinate, vec2(0.0, -2.0)));

    largest = max(largest, vec2(left_left, top_top));
    edges *= step(vec2(max(largest.x, largest.y)), LOCAL_CONTRAST_ADAPTATION * change);

    return vec4(edges, 0.0, 1.0);
}
