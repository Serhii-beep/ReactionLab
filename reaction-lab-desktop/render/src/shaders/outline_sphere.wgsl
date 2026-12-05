struct SphereHullFragment {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) view_center_radius: vec4<f32>,
}

struct SphereHullOutput {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
    @builtin(sample_mask) coverage: u32,
}

@vertex
fn vertex_main(@builtin(vertex_index) corner_index: u32, @location(0) center_radius: vec4<f32>) -> SphereHullFragment {
    let view_center = (frame.view * vec4(center_radius.xyz, 1.0)).xyz;

    return SphereHullFragment(
        impostor_corner(view_center, center_radius.w, corner_index),
        vec4(view_center, center_radius.w),
    );
}

@fragment
fn fragment_main(fragment: SphereHullFragment) -> SphereHullOutput {
    let view_center = fragment.view_center_radius.xyz;
    let radius = fragment.view_center_radius.w;
    let radius_squared = radius * radius;
    let coverage = impostor_coverage(fragment.clip_position.xy, view_center, radius);
    let ray = view_ray(fragment.clip_position.xy);
    let center_offset = offset_from_ray(ray, view_center);
    let center_offset_squared = dot(center_offset, center_offset);
    let view_position = select(
        view_center - normalize(center_offset) * radius,
        ray * (dot(ray, view_center) + sqrt(max(radius_squared - center_offset_squared, 0.0))),
        center_offset_squared <= radius_squared,
    );
    let clip = frame.projection * vec4(view_position, 1.0);
    let position = (frame.inverse_view * vec4(view_position, 1.0)).xyz;

    return SphereHullOutput(outline_color(position), clip.z / clip.w, coverage);
}
