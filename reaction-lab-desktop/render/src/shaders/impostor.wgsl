fn sample_offset(index: u32) -> vec2<f32> {
    var offsets = array<vec2<f32>, 4>(
        vec2(-0.125, -0.375),
        vec2(0.375, -0.125),
        vec2(-0.375, 0.125),
        vec2(0.125, 0.375),
    );

    return select(vec2(0.0), offsets[index], SAMPLE_COUNT > 1u);
}

fn view_ray(pixel: vec2<f32>) -> vec3<f32> {
    let ndc = vec2(pixel.x / frame.render_size.x * 2.0 - 1.0, 1.0 - pixel.y / frame.render_size.y * 2.0);
    let far_point = frame.inverse_projection * vec4(ndc, 1.0, 1.0);

    return normalize(far_point.xyz / far_point.w);
}

fn offset_from_ray(ray: vec3<f32>, center: vec3<f32>) -> vec3<f32> {
    return center - ray * dot(ray, center);
}

fn impostor_corner(view_center: vec3<f32>, radius: f32, corner_index: u32) -> vec4<f32> {
    let distance = length(view_center);

    if distance <= radius {
        return vec4(0.0, 0.0, 0.0, 1.0);
    }

    let corner = vec2(f32(corner_index & 1u), f32(corner_index >> 1u)) * 2.0 - 1.0;
    let toward = view_center / distance;
    let across = select(vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), abs(toward.y) < 0.99);
    let side = normalize(cross(toward, across));
    let up = cross(side, toward);
    let half_size = radius * distance / sqrt(distance * distance - radius * radius);

    return frame.projection * vec4(view_center + (side * corner.x + up * corner.y) * half_size, 1.0);
}

fn impostor_coverage(pixel: vec2<f32>, view_center: vec3<f32>, radius: f32) -> u32 {
    var coverage = 0u;

    for (var index = 0u; index < SAMPLE_COUNT; index++) {
        let center_offset = offset_from_ray(view_ray(pixel + sample_offset(index)), view_center);

        if dot(center_offset, center_offset) <= radius * radius {
            coverage |= 1u << index;
        }
    }

    return coverage;
}
