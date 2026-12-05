fn visible_vapor(scalars_value: vec4<f32>) -> f32 {
    return scalars_value.g * (1.0 - smoothstep(settings.mist.y, settings.mist.x, settings.mist.z + scalars_value.r));
}

fn scattering_of(scalars_value: vec4<f32>) -> f32 {
    return visible_vapor(scalars_value) + scalars_value.a;
}
