use wgpu::Color;

use crate::srgb::srgb_decode;

pub(crate) struct DirectionalLook {
    pub(crate) intensity: f64,
    pub(crate) color: Color,
}

impl DirectionalLook {
    pub(crate) fn new(intensity: f64, srgb_hex: u32) -> Self {
        let channel = |shift: u32| srgb_decode(f64::from((srgb_hex >> shift) & 0xff) / 255.0);

        Self { intensity, color: Color { r: channel(16), g: channel(8), b: channel(0), a: 1.0 } }
    }
}
