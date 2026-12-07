use reaction_lab_render::wgpu::Color;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct RgbDescription {
    r: f64,
    g: f64,
    b: f64,
}

impl From<RgbDescription> for Color {
    fn from(rgb: RgbDescription) -> Self {
        Self { r: rgb.r, g: rgb.g, b: rgb.b, a: 1.0 }
    }
}

impl From<RgbDescription> for [f64; 3] {
    fn from(rgb: RgbDescription) -> Self {
        [rgb.r, rgb.g, rgb.b]
    }
}
