struct BondInstance {
    @location(2) column_x: vec3<f32>,
    @location(3) column_y: vec3<f32>,
    @location(4) column_z: vec3<f32>,
    @location(5) translation: vec3<f32>,
    @location(6) color_roughness: vec4<f32>,
    @location(7) clearcoat_emissive: vec2<f32>,
    @location(8) glow: vec3<f32>,
}

struct BondFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) view_normal: vec3<f32>,
    @location(2) @interpolate(flat) color_roughness: vec4<f32>,
    @location(3) @interpolate(flat) clearcoat_emissive: vec2<f32>,
    @location(4) @interpolate(flat) glow: vec3<f32>,
}

@vertex
fn vertex_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    instance: BondInstance,
) -> BondFragment {
    let model = mat3x3(instance.column_x, instance.column_y, instance.column_z);
    let world_position = model * position + instance.translation;
    let scaled_normal = normal / vec3(dot(model[0], model[0]), dot(model[1], model[1]), dot(model[2], model[2]));
    let world_normal = model * scaled_normal;

    return BondFragment(
        frame.view_projection * vec4(world_position, 1.0),
        world_position,
        normalize((frame.view * vec4(world_normal, 0.0)).xyz),
        instance.color_roughness,
        instance.clearcoat_emissive,
        instance.glow,
    );
}

@fragment
fn fragment_main(fragment: BondFragment) -> @location(0) vec4<f32> {
    let view_normal = normalize(fragment.view_normal);
    let geometry_roughness = geometry_roughness_of(view_normal);
    let normal = normalize((frame.inverse_view * vec4(view_normal, 0.0)).xyz);
    let color = fragment.color_roughness.rgb;
    let finish = SurfaceFinish(
        color,
        fragment.color_roughness.w,
        fragment.clearcoat_emissive.x,
        color * fragment.clearcoat_emissive.y + fragment.glow,
    );
    let radiance = shaded_surface(
        fragment.world_position,
        normal,
        geometry_roughness,
        finish,
        webgl_pixel(fragment.clip_position),
    );

    return lit_color(radiance, fragment.world_position);
}
