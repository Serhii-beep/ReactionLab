struct BlurSettings {
    source_size: vec4<f32>,
    direction: vec4<f32>,
    background: vec4<f32>,
}

@group(0) @binding(0) var<uniform> blur: BlurSettings;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var blur_sampler: sampler;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2(f32((index << 1u) & 2u), f32(index & 2u));

    return vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn reduce_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let target_size = blur.direction.zw;
    let uv = position.xy / target_size;
    let color = textureSampleLevel(source, blur_sampler, uv, 0.0);

    return vec4(color.rgb + blur.background.rgb * (1.0 - color.a), 1.0);
}

@fragment
fn blur_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = 1.0 / blur.source_size.xy;
    let uv = position.xy * texel;
    let sigma = blur.direction.z;
    let reach = i32(ceil(3.0 * sigma));
    var total = vec4(0.0);
    var weights = 0.0;

    for (var offset = -reach; offset <= reach; offset++) {
        let distance = f32(offset);
        let weight = exp(-(distance * distance) / (2.0 * sigma * sigma));

        total += textureSampleLevel(source, blur_sampler, uv + blur.direction.xy * distance * texel, 0.0) * weight;
        weights += weight;
    }

    return total / weights;
}
