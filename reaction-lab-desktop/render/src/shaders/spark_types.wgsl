struct SparkLaunch {
    place_seconds: vec4<f32>,
    velocity_kelvin: vec4<f32>,
    traits: vec4<f32>,
}

struct SparkState {
    place: vec4<f32>,
    motion: vec4<f32>,
}

const LIFE_PER_COOLING: f32 = 4.0;
