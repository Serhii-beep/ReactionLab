struct UiFrame {
    viewport: vec4<f32>,
    backdrop_rect: vec4<f32>,
    page_color: vec4<f32>,
    backdrop_flags: vec4<f32>,
}

@group(0) @binding(0) var<uniform> frame: UiFrame;
@group(0) @binding(1) var backdrop: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var icon_atlas: texture_2d<f32>;

fn device_position(pixel: vec2<f32>) -> vec4<f32> {
    return vec4(pixel.x / frame.viewport.x * 2.0 - 1.0, 1.0 - pixel.y / frame.viewport.y * 2.0, 0.0, 1.0);
}

fn quad_corner(vertex: u32) -> vec2<f32> {
    return vec2(f32(vertex & 1u), f32(vertex >> 1u));
}

fn outside_clip(point: vec2<f32>, clip: vec4<f32>) -> bool {
    return point.x < clip.x || point.y < clip.y || point.x >= clip.x + clip.z || point.y >= clip.y + clip.w;
}

fn rounded_box(point: vec2<f32>, half: vec2<f32>, radii: vec4<f32>) -> f32 {
    var radius = select(radii.z, radii.y, point.y < 0.0);

    if point.x < 0.0 {
        radius = select(radii.w, radii.x, point.y < 0.0);
    }

    let corner = abs(point) - half + radius;

    return min(max(corner.x, corner.y), 0.0) + length(max(corner, vec2(0.0))) - radius;
}
