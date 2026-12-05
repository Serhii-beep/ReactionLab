struct GuideFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) color: vec4<f32>,
}

@vertex
fn vertex_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) model_x: vec4<f32>,
    @location(3) model_y: vec4<f32>,
    @location(4) model_z: vec4<f32>,
    @location(5) model_w: vec4<f32>,
    @location(6) color: vec4<f32>,
) -> GuideFragment {
    let model = mat4x4<f32>(model_x, model_y, model_z, model_w);
    let world_position = (model * vec4(position, 1.0)).xyz;

    return GuideFragment(frame.view_projection * vec4(world_position, 1.0), world_position, color);
}

@fragment
fn fragment_main(fragment: GuideFragment) -> @location(0) vec4<f32> {
    let fog_factor = smoothstep(frame.fog_near_far.x, frame.fog_near_far.y, fog_depth_of(fragment.world_position));

    if DISPLAY_REFERRED {
        return vec4(mix(srgb_transfer(fragment.color.rgb), frame.fog_color.rgb, fog_factor), fragment.color.a);
    }

    return vec4(mix(fragment.color.rgb, frame.fog_color.rgb, fog_factor), fragment.color.a);
}
