struct CanvasSettings {
    surface_size: vec4<f32>,
    bench_rect: vec4<f32>,
    background: vec4<f32>,
}

@group(0) @binding(0) var canvas: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
@group(0) @binding(2) var<uniform> settings: CanvasSettings;

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let local = (position.xy - settings.bench_rect.xy) / settings.bench_rect.zw;

    if any(local < vec2(0.0)) || any(local > vec2(1.0)) {
        return vec4(settings.background.rgb, 1.0);
    }

    let color = textureSampleLevel(canvas, linear_sampler, local, 0.0);

    return vec4(color.rgb + settings.background.rgb * (1.0 - color.a), 1.0);
}
