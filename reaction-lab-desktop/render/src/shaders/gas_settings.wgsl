struct GasSettings {
    grid: vec4<f32>,
    origin: vec4<f32>,
    physics: vec4<f32>,
    scalar_keep: vec4<f32>,
    mist: vec4<f32>,
    light: vec4<f32>,
    flow: vec4<f32>,
    look: vec4<f32>,
    source_places: array<vec4<f32>, 40>,
    source_feeds: array<vec4<f32>, 40>,
    source_particles: array<vec4<f32>, 10>,
    obstacle_places: array<vec4<f32>, 48>,
    obstacle_velocities: array<vec4<f32>, 48>,
}

@group(0) @binding(0) var<uniform> settings: GasSettings;
@group(0) @binding(1) var field_sampler: sampler;
