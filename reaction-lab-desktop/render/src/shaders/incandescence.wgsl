const INCANDESCENCE_LOWEST_KELVIN: f32 = 798.0;
const INCANDESCENCE_HIGHEST_KELVIN: f32 = 3500.0;

fn incandescence(kelvin: f32) -> vec3<f32> {
    let last = i32(textureDimensions(incandescence_table).x) - 1;
    let share = (kelvin - INCANDESCENCE_LOWEST_KELVIN) / (INCANDESCENCE_HIGHEST_KELVIN - INCANDESCENCE_LOWEST_KELVIN);
    let entry = clamp(share, 0.0, 1.0) * f32(last);
    let lower = i32(floor(entry));
    let below = textureLoad(incandescence_table, vec2(lower, 0), 0).rgb;
    let above = textureLoad(incandescence_table, vec2(min(lower + 1, last), 0), 0).rgb;

    return mix(below, above, entry - f32(lower));
}
