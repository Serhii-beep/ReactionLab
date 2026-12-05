pub(crate) const LIT_SHADER_PRELUDE: &str = concat!(
    include_str!("shaders/physical_lighting.wgsl"),
    include_str!("shaders/cube_uv.wgsl"),
    include_str!("shaders/tone_mapping.wgsl"),
    include_str!("shaders/webgl_space.wgsl"),
    include_str!("shaders/bench_frame.wgsl"),
    include_str!("shaders/shadow_sampling.wgsl"),
    include_str!("shaders/surface_shading.wgsl"),
);

pub(crate) const FLAT_SHADER_PRELUDE: &str =
    concat!(include_str!("shaders/tone_mapping.wgsl"), include_str!("shaders/bench_frame.wgsl"));
