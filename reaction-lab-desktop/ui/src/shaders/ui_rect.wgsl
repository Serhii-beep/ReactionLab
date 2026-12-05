struct RectInput {
    @location(0) rect: vec4<f32>,
    @location(1) radii: vec4<f32>,
    @location(2) border_widths: vec4<f32>,
    @location(3) fill: vec4<f32>,
    @location(4) border_color: vec4<f32>,
    @location(5) clip: vec4<f32>,
    @location(6) flags: vec4<f32>,
}

struct RectFragment {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) rect: vec4<f32>,
    @location(1) @interpolate(flat) radii: vec4<f32>,
    @location(2) @interpolate(flat) border_widths: vec4<f32>,
    @location(3) @interpolate(flat) fill: vec4<f32>,
    @location(4) @interpolate(flat) border_color: vec4<f32>,
    @location(5) @interpolate(flat) clip: vec4<f32>,
    @location(6) @interpolate(flat) flags: vec4<f32>,
}

const GLASS_SATURATION: f32 = 1.4;

@vertex
fn vertex_main(@builtin(vertex_index) vertex: u32, instance: RectInput) -> RectFragment {
    let expanded = vec4(instance.rect.xy - 1.0, instance.rect.zw + 2.0);
    var fragment: RectFragment;

    fragment.position = device_position(expanded.xy + quad_corner(vertex) * expanded.zw);
    fragment.rect = instance.rect;
    fragment.radii = instance.radii;
    fragment.border_widths = instance.border_widths;
    fragment.fill = instance.fill;
    fragment.border_color = instance.border_color;
    fragment.clip = instance.clip;
    fragment.flags = instance.flags;

    return fragment;
}

fn saturated(color: vec3<f32>, amount: f32) -> vec3<f32> {
    let saturation = mat3x3<f32>(
        vec3(0.213 + 0.787 * amount, 0.213 - 0.213 * amount, 0.213 - 0.213 * amount),
        vec3(0.715 - 0.715 * amount, 0.715 + 0.285 * amount, 0.715 - 0.715 * amount),
        vec3(0.072 - 0.072 * amount, 0.072 - 0.072 * amount, 0.072 + 0.928 * amount),
    );

    return clamp(saturation * color, vec3(0.0), vec3(1.0));
}

fn glass_over(point: vec2<f32>, fill: vec4<f32>) -> vec4<f32> {
    var below = frame.page_color.rgb;
    let backdrop_uv = (point - frame.backdrop_rect.xy) / frame.backdrop_rect.zw;

    if frame.backdrop_flags.x > 0.5 && all(backdrop_uv >= vec2(0.0)) && all(backdrop_uv <= vec2(1.0)) {
        below = textureSampleLevel(backdrop, linear_sampler, backdrop_uv, 0.0).rgb;
    }

    return vec4(fill.rgb * fill.a + saturated(below, GLASS_SATURATION) * (1.0 - fill.a), 1.0);
}

@fragment
fn fragment_main(fragment: RectFragment) -> @location(0) vec4<f32> {
    let point = fragment.position.xy;

    if outside_clip(point, fragment.clip) {
        discard;
    }

    let half = fragment.rect.zw * 0.5;
    let outer = clamp(0.5 - rounded_box(point - fragment.rect.xy - half, half, fragment.radii), 0.0, 1.0);
    let widths = fragment.border_widths;
    let inner_start = fragment.rect.xy + vec2(widths.w, widths.x);
    let inner_end = fragment.rect.xy + fragment.rect.zw - vec2(widths.y, widths.z);
    let inner_half = max((inner_end - inner_start) * 0.5, vec2(0.0));
    let inner_radii = max(
        fragment.radii - vec4(max(widths.w, widths.x), max(widths.x, widths.y), max(widths.y, widths.z), max(widths.z, widths.w)),
        vec4(0.0),
    );
    var inner = 0.0;

    if all(inner_half > vec2(0.0)) {
        inner = clamp(0.5 - rounded_box(point - inner_start - inner_half, inner_half, inner_radii), 0.0, 1.0);
    }

    var fill = fragment.fill;

    if fragment.flags.x > 0.5 {
        fill = glass_over(point, fill);
    }

    let fill_color = vec4(fill.rgb * fill.a, fill.a);
    let border_color = vec4(fragment.border_color.rgb * fragment.border_color.a, fragment.border_color.a);
    var color = fill_color;

    if any(widths > vec4(0.0)) {
        color = mix(border_color, fill_color, inner);
    }

    return color * outer;
}
