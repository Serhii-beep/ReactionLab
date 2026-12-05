struct BenchFrame {
    view_projection: mat4x4<f32>,
    projection: mat4x4<f32>,
    inverse_projection: mat4x4<f32>,
    view: mat4x4<f32>,
    inverse_view: mat4x4<f32>,
    shadow_matrix: mat4x4<f32>,
    camera_position: vec4<f32>,
    camera_forward: vec4<f32>,
    key_direction: vec4<f32>,
    key_radiance: vec4<f32>,
    rim_direction: vec4<f32>,
    rim_radiance: vec4<f32>,
    fill_sky_radiance: vec4<f32>,
    fill_ground_radiance: vec4<f32>,
    fog_color: vec4<f32>,
    fog_near_far: vec4<f32>,
    environment_intensity: vec4<f32>,
    stage_scale: vec4<f32>,
    exposure: vec4<f32>,
    shadow: vec4<f32>,
    render_size: vec4<f32>,
    reaction_light_count: vec4<f32>,
    reaction_light_spheres: array<vec4<f32>, 8>,
    reaction_light_radiances: array<vec4<f32>, 8>,
}

@group(0) @binding(0) var<uniform> frame: BenchFrame;
@group(0) @binding(1) var environment_atlas: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var dfg_table: texture_2d<f32>;
@group(0) @binding(4) var shadow_map: texture_depth_2d;
@group(0) @binding(5) var shadow_sampler: sampler_comparison;

override DISPLAY_REFERRED: bool = false;
override SAMPLE_COUNT: u32 = 4u;

fn fog_depth_of(position: vec3<f32>) -> f32 {
    return dot(position - frame.camera_position.xyz, frame.camera_forward.xyz);
}

fn fog_factor_of(position: vec3<f32>) -> f32 {
    return smoothstep(frame.fog_near_far.x, frame.fog_near_far.y, fog_depth_of(position));
}

fn webgl_pixel(position: vec4<f32>) -> vec2<f32> {
    return vec2(position.x, frame.render_size.y - position.y);
}
