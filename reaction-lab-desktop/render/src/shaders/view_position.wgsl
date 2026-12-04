fn view_position(depth: f32, coordinate: vec2<f32>, projection_inverse: mat4x4<f32>) -> vec3<f32> {
    let ndc = coordinate * 2.0 - 1.0;
    let ndc_z = depth * 2.0 - 1.0;
    let view = vec3(
        projection_inverse[0][0] * ndc.x + projection_inverse[3][0],
        projection_inverse[1][1] * ndc.y + projection_inverse[3][1],
        projection_inverse[3][2],
    );
    let inverse_w = 1.0 / (projection_inverse[2][3] * ndc_z + projection_inverse[3][3]);

    return view * inverse_w;
}

fn depth_normal(
    depth: texture_2d<f32>,
    coordinate: vec2<f32>,
    resolution: vec2<f32>,
    projection_inverse: mat4x4<f32>,
) -> vec3<f32> {
    let texel = vec2<i32>(coordinate * resolution);
    let center = load_texel(depth, texel).x;
    let left_2 = load_texel(depth, texel - vec2(2, 0)).x;
    let left_1 = load_texel(depth, texel - vec2(1, 0)).x;
    let right_1 = load_texel(depth, texel + vec2(1, 0)).x;
    let right_2 = load_texel(depth, texel + vec2(2, 0)).x;
    let bottom_2 = load_texel(depth, texel - vec2(0, 2)).x;
    let bottom_1 = load_texel(depth, texel - vec2(0, 1)).x;
    let top_1 = load_texel(depth, texel + vec2(0, 1)).x;
    let top_2 = load_texel(depth, texel + vec2(0, 2)).x;
    let left_change = abs((2.0 * left_1 - left_2) - center);
    let right_change = abs((2.0 * right_1 - right_2) - center);
    let bottom_change = abs((2.0 * bottom_1 - bottom_2) - center);
    let top_change = abs((2.0 * top_1 - top_2) - center);
    let center_position = view_position(center, coordinate, projection_inverse);
    let step_x = vec2(1.0 / resolution.x, 0.0);
    let step_y = vec2(0.0, 1.0 / resolution.y);
    var along_x = -center_position + view_position(right_1, coordinate + step_x, projection_inverse);
    var along_y = -center_position + view_position(top_1, coordinate + step_y, projection_inverse);

    if left_change < right_change {
        along_x = center_position - view_position(left_1, coordinate - step_x, projection_inverse);
    }

    if bottom_change < top_change {
        along_y = center_position - view_position(bottom_1, coordinate - step_y, projection_inverse);
    }

    return normalize(cross(along_x, along_y));
}
