struct AtomInstance {
    @location(0) center_radius: vec4<f32>,
    @location(1) color_roughness: vec4<f32>,
    @location(2) clearcoat_emissive: vec2<f32>,
    @location(3) glow: vec3<f32>,
}

struct AtomFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) view_center_radius: vec4<f32>,
    @location(1) @interpolate(flat) color_roughness: vec4<f32>,
    @location(2) @interpolate(flat) clearcoat_emissive: vec2<f32>,
    @location(3) @interpolate(flat) glow: vec3<f32>,
}

struct AtomOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
    @builtin(sample_mask) coverage: u32,
}

@vertex
fn vertex_main(@builtin(vertex_index) corner_index: u32, instance: AtomInstance) -> AtomFragment {
    let view_center = (frame.view * vec4(instance.center_radius.xyz, 1.0)).xyz;
    let radius = instance.center_radius.w;

    return AtomFragment(
        impostor_corner(view_center, radius, corner_index),
        vec4(view_center, radius),
        instance.color_roughness,
        instance.clearcoat_emissive,
        instance.glow,
    );
}

@fragment
fn fragment_main(fragment: AtomFragment) -> AtomOutput {
    let view_center = fragment.view_center_radius.xyz;
    let radius = fragment.view_center_radius.w;
    let radius_squared = radius * radius;
    let coverage = impostor_coverage(fragment.clip_position.xy, view_center, radius);
    let ray = view_ray(fragment.clip_position.xy);
    let center_offset = offset_from_ray(ray, view_center);
    let center_offset_squared = dot(center_offset, center_offset);
    let view_position = select(
        view_center - normalize(center_offset) * radius,
        ray * (dot(ray, view_center) - sqrt(max(radius_squared - center_offset_squared, 0.0))),
        center_offset_squared <= radius_squared,
    );
    let view_normal = (view_position - view_center) / radius;
    let geometry_roughness = geometry_roughness_of(view_normal);
    let position = (frame.inverse_view * vec4(view_position, 1.0)).xyz;
    let normal = normalize((frame.inverse_view * vec4(view_normal, 0.0)).xyz);
    let color = fragment.color_roughness.rgb;
    let finish = SurfaceFinish(
        color,
        fragment.color_roughness.w,
        fragment.clearcoat_emissive.x,
        color * fragment.clearcoat_emissive.y + fragment.glow,
    );
    let radiance = shaded_surface(position, normal, geometry_roughness, finish, webgl_pixel(fragment.clip_position));
    let clip = frame.projection * vec4(view_position, 1.0);

    return AtomOutput(lit_color(radiance, position), clip.z / clip.w, coverage);
}
