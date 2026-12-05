@group(1) @binding(0) var<uniform> accent: vec4<f32>;

fn outline_color(position: vec3<f32>) -> vec4<f32> {
    let fog_factor = fog_factor_of(position);

    if DISPLAY_REFERRED {
        return vec4(mix(srgb_transfer(accent.rgb), frame.fog_color.rgb, fog_factor), 1.0);
    }

    return vec4(mix(accent.rgb, frame.fog_color.rgb, fog_factor), 1.0);
}
