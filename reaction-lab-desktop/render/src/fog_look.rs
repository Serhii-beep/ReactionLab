use wgpu::Color;

pub(crate) struct FogLook {
    pub(crate) color: Color,
    pub(crate) near: f64,
    pub(crate) far: f64,
}
