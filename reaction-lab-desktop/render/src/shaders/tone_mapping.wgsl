const ACES_INPUT = mat3x3<f32>(
    vec3(0.59719, 0.07600, 0.02840),
    vec3(0.35458, 0.90834, 0.13383),
    vec3(0.04823, 0.01566, 0.83777),
);

const ACES_OUTPUT = mat3x3<f32>(
    vec3(1.60475, -0.10208, -0.00327),
    vec3(-0.53108, 1.10813, -0.07276),
    vec3(-0.07367, -0.00605, 1.07602),
);

fn rrt_and_odt_fit(value: vec3<f32>) -> vec3<f32> {
    let numerator = value * (value + 0.0245786) - 0.000090537;
    let denominator = value * (0.983729 * value + 0.4329510) + 0.238081;

    return numerator / denominator;
}

fn aces_filmic(radiance: vec3<f32>, exposure: f32) -> vec3<f32> {
    var color = radiance * (exposure / 0.6);
    color = ACES_INPUT * color;
    color = rrt_and_odt_fit(color);
    color = ACES_OUTPUT * color;

    return saturate(color);
}

fn srgb_transfer(value: vec3<f32>) -> vec3<f32> {
    return select(pow(value, vec3(0.41666)) * 1.055 - vec3(0.055), value * 12.92, value <= vec3(0.0031308));
}
