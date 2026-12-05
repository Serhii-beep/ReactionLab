struct ShadowInput {
    @location(0) shadow_rect: vec4<f32>,
    @location(1) shadow_radii: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) clip: vec4<f32>,
    @location(4) hole_rect: vec4<f32>,
    @location(5) hole_radii: vec4<f32>,
    @location(6) blur: vec4<f32>,
}

struct ShadowFragment {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) shadow_rect: vec4<f32>,
    @location(1) @interpolate(flat) shadow_radii: vec4<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) clip: vec4<f32>,
    @location(4) @interpolate(flat) hole_rect: vec4<f32>,
    @location(5) @interpolate(flat) hole_radii: vec4<f32>,
    @location(6) @interpolate(flat) blur: vec4<f32>,
}

@vertex
fn vertex_main(@builtin(vertex_index) vertex: u32, instance: ShadowInput) -> ShadowFragment {
    let reach = 3.0 * instance.blur.x + 1.0;
    let expanded = vec4(instance.shadow_rect.xy - reach, instance.shadow_rect.zw + 2.0 * reach);
    var fragment: ShadowFragment;

    fragment.position = device_position(expanded.xy + quad_corner(vertex) * expanded.zw);
    fragment.shadow_rect = instance.shadow_rect;
    fragment.shadow_radii = instance.shadow_radii;
    fragment.color = instance.color;
    fragment.clip = instance.clip;
    fragment.hole_rect = instance.hole_rect;
    fragment.hole_radii = instance.hole_radii;
    fragment.blur = instance.blur;

    return fragment;
}

fn gaussian(offset: f32, sigma: f32) -> f32 {
    return exp(-(offset * offset) / (2.0 * sigma * sigma)) / (sqrt(2.0 * 3.14159265) * sigma);
}

fn error_function(value: vec2<f32>) -> vec2<f32> {
    let sign_of = sign(value);
    let magnitude = abs(value);
    var rational = 1.0 + (0.278393 + (0.230389 + 0.078108 * (magnitude * magnitude)) * magnitude) * magnitude;

    rational = rational * rational;

    return sign_of - sign_of / (rational * rational);
}

fn shadow_row(across: f32, along: f32, sigma: f32, corner: f32, half: vec2<f32>) -> f32 {
    let inset = min(half.y - corner - abs(along), 0.0);
    let curved = half.x - corner + sqrt(max(0.0, corner * corner - inset * inset));
    let integral = 0.5 + 0.5 * error_function((across + vec2(-curved, curved)) * (sqrt(0.5) / sigma));

    return integral.y - integral.x;
}

fn blurred_box(point: vec2<f32>, rect: vec4<f32>, corner: f32, sigma: f32) -> f32 {
    let half = rect.zw * 0.5;
    let local = point - rect.xy - half;
    let low = local.y - half.y;
    let high = local.y + half.y;
    let start = clamp(-3.0 * sigma, low, high);
    let end = clamp(3.0 * sigma, low, high);
    let step_size = (end - start) / 4.0;
    var along = start + step_size * 0.5;
    var value = 0.0;

    for (var sample = 0; sample < 4; sample++) {
        value += shadow_row(local.x, local.y - along, sigma, corner, half) * gaussian(along, sigma) * step_size;
        along += step_size;
    }

    return value;
}

@fragment
fn fragment_main(fragment: ShadowFragment) -> @location(0) vec4<f32> {
    let point = fragment.position.xy;

    if outside_clip(point, fragment.clip) {
        discard;
    }

    let sigma = fragment.blur.x;
    var coverage = 0.0;

    if sigma < 0.5 {
        let half = fragment.shadow_rect.zw * 0.5;

        coverage = clamp(0.5 - rounded_box(point - fragment.shadow_rect.xy - half, half, fragment.shadow_radii), 0.0, 1.0);
    } else {
        let corner = min(fragment.shadow_radii.x, min(fragment.shadow_rect.z, fragment.shadow_rect.w) * 0.5);

        coverage = blurred_box(point, fragment.shadow_rect, corner, sigma);
    }

    let hole_half = fragment.hole_rect.zw * 0.5;
    let hole = clamp(0.5 - rounded_box(point - fragment.hole_rect.xy - hole_half, hole_half, fragment.hole_radii), 0.0, 1.0);
    let alpha = fragment.color.a * coverage * (1.0 - hole);

    return vec4(fragment.color.rgb * alpha, alpha);
}
