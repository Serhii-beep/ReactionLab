struct SmaaSettings {
    resolution: vec4<f32>,
}

@group(0) @binding(0) var<uniform> settings: SmaaSettings;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var weights: texture_2d<f32>;
@group(0) @binding(3) var linear_sampler: sampler;

fn sampled(texture: texture_2d<f32>, coordinate: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(texture, linear_sampler, flipped(coordinate), 0.0);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let resolution = settings.resolution.xy;
    let texel_size = 1.0 / resolution;
    let coordinate = webgl_fragment(position, resolution) / resolution;
    let own = sampled(weights, coordinate);
    let amounts = vec4(
        sampled(weights, coordinate + texel_size * vec2(1.0, 0.0)).a,
        sampled(weights, coordinate + texel_size * vec2(0.0, 1.0)).g,
        own.b,
        own.r,
    );
    var color = textureLoad(scene, vec2<i32>(position.xy), 0);

    if dot(amounts, vec4(1.0)) >= 1e-5 {
        let horizontal = max(amounts.x, amounts.z) > max(amounts.y, amounts.w);
        var offset = vec4(0.0, amounts.y, 0.0, amounts.w);
        var weight = amounts.yw;

        if horizontal {
            offset = vec4(amounts.x, 0.0, amounts.z, 0.0);
            weight = amounts.xz;
        }

        weight /= dot(weight, vec2(1.0));

        let coordinates = offset * vec4(texel_size, -texel_size) + coordinate.xyxy;

        color = weight.x * sampled(scene, coordinates.xy);
        color += weight.y * sampled(scene, coordinates.zw);
    }

    return vec4(color.rgb, clamp(color.a, 0.0, 1.0));
}
