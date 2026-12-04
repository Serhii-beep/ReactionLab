struct OutputSettings {
    resolution: vec4<f32>,
    exposure_vignette: vec4<f32>,
}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var<uniform> settings: OutputSettings;

fn vignette_falloff(start: f32, end: f32, value: f32) -> f32 {
    let amount = clamp((value - start) / (end - start), 0.0, 1.0);

    return amount * amount * (3.0 - 2.0 * amount);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let resolution = settings.resolution.xy;
    let coordinate = webgl_fragment(position, resolution) / resolution;
    let radiance = textureLoad(scene, vec2<i32>(position.xy), 0);
    let darkness = settings.exposure_vignette.y;
    let offset = settings.exposure_vignette.z;
    let reach = distance(coordinate, vec2(0.5)) * (darkness + offset);
    let vignetted = radiance.rgb * vignette_falloff(0.8, offset * 0.799, reach);

    return vec4(srgb_transfer(aces_filmic(vignetted, settings.exposure_vignette.x)), clamp(radiance.a, 0.0, 1.0));
}
