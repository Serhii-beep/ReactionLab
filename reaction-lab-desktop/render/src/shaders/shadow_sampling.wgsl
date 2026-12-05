const SHADOW_TAPS: i32 = 5;
const GOLDEN_ANGLE: f32 = 2.399963229728653;

fn interleaved_gradient_noise(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715))));
}

fn vogel_disk_sample(index: i32, count: i32, rotation: f32) -> vec2<f32> {
    let radius = sqrt((f32(index) + 0.5) / f32(count));
    let angle = f32(index) * GOLDEN_ANGLE + rotation;

    return vec2(cos(angle), sin(angle)) * radius;
}

fn key_light_shadow(position: vec3<f32>, normal: vec3<f32>, pixel: vec2<f32>) -> f32 {
    let projected = frame.shadow_matrix * vec4(position + normal * frame.shadow.y, 1.0);
    let coordinate = projected.xyz / projected.w + vec3(0.0, 0.0, frame.shadow.x);
    let in_frustum = coordinate.x >= 0.0 && coordinate.x <= 1.0 && coordinate.y >= 0.0 && coordinate.y <= 1.0;

    if !in_frustum || coordinate.z > 1.0 {
        return 1.0;
    }

    let radius = frame.shadow.z / f32(textureDimensions(shadow_map).x);
    let rotation = interleaved_gradient_noise(pixel) * 2.0 * PI;
    var lit = 0.0;

    for (var tap = 0; tap < SHADOW_TAPS; tap++) {
        let sample = coordinate.xy + vogel_disk_sample(tap, SHADOW_TAPS, rotation) * radius;

        lit += textureSampleCompareLevel(shadow_map, shadow_sampler, flipped(sample), coordinate.z);
    }

    return mix(1.0, lit * 0.2, frame.shadow.w);
}
