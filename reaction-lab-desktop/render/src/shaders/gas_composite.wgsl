@group(0) @binding(0) var gas: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> frame_size: vec4<f32>;

@fragment
fn composite_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = webgl_fragment(position, frame_size.xy) / frame_size.xy;

    return textureSampleLevel(gas, linear_sampler, flipped(uv), 0.0);
}
