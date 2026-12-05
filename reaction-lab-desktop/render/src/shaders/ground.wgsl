struct GroundMaterial {
    color: vec4<f32>,
    roughness: vec4<f32>,
}

struct GroundFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
}

@group(1) @binding(0) var<uniform> ground: GroundMaterial;

@vertex
fn vertex_main(@location(0) position: vec3<f32>, @location(1) normal: vec3<f32>) -> GroundFragment {
    let world_position = position * frame.stage_scale.x;

    return GroundFragment(frame.view_projection * vec4(world_position, 1.0), world_position, normal);
}

@fragment
fn fragment_main(fragment: GroundFragment) -> @location(0) vec4<f32> {
    let normal = normalize(fragment.world_normal);
    let geometry_roughness = geometry_roughness_of((frame.view * vec4(normal, 0.0)).xyz);
    let finish = SurfaceFinish(ground.color.rgb, ground.roughness.x, 0.0, vec3(0.0));
    let radiance = shaded_surface(
        fragment.world_position,
        normal,
        geometry_roughness,
        finish,
        webgl_pixel(fragment.clip_position),
    );

    return lit_color(radiance, fragment.world_position);
}
