use wgpu::Color;

use crate::ThemeColors;
use crate::directional_look::DirectionalLook;
use crate::fill_look::FillLook;
use crate::fog_look::FogLook;
use crate::srgb::{as_canvas_paints, srgb_decode};

pub struct Look {
    pub(crate) exposure: f64,
    pub(crate) environment_intensity: f64,
    pub(crate) key: DirectionalLook,
    pub(crate) rim: DirectionalLook,
    pub(crate) fill: FillLook,
    pub(crate) ground: Color,
    pub(crate) fog: FogLook,
    pub(crate) background: Color,
    pub(crate) vignette: f64,
    pub(crate) occlusion: Color,
}

impl Look {
    const OCCLUSION_DARKENING: f64 = 0.3;

    pub fn light() -> Self {
        let colors = &ThemeColors::LIGHT;

        Self {
            exposure: 0.92,
            environment_intensity: 0.5,
            key: DirectionalLook::new(2.6, 0xfff1e0),
            rim: DirectionalLook::new(1.2, 0xffffff),
            fill: FillLook {
                intensity: 0.7,
                sky: as_canvas_paints(colors.surface_raised),
                ground: as_canvas_paints(colors.surface_void),
            },
            ground: as_canvas_paints(colors.surface_raised),
            fog: FogLook { color: as_canvas_paints(colors.surface_void), near: 20.0, far: 46.0 },
            background: as_canvas_paints(colors.surface_void),
            vignette: 0.3,
            occlusion: occlusion_color(as_canvas_paints(colors.surface_void)),
        }
    }

    pub fn dark() -> Self {
        let colors = &ThemeColors::DARK;

        Self {
            exposure: 1.0,
            environment_intensity: 0.55,
            key: DirectionalLook::new(2.2, 0xfff1e0),
            rim: DirectionalLook::new(1.4, 0xcfe6ff),
            fill: FillLook {
                intensity: 0.5,
                sky: as_canvas_paints(colors.surface_active),
                ground: as_canvas_paints(colors.surface_void),
            },
            ground: as_canvas_paints(colors.surface_base),
            fog: FogLook { color: as_canvas_paints(colors.surface_void), near: 20.0, far: 46.0 },
            background: as_canvas_paints(colors.surface_void),
            vignette: 0.45,
            occlusion: occlusion_color(as_canvas_paints(colors.surface_void)),
        }
    }
}

fn occlusion_color(fog: Color) -> Color {
    let darkened = |channel: f64| srgb_decode(channel * Look::OCCLUSION_DARKENING);

    Color { r: darkened(fog.r), g: darkened(fog.g), b: darkened(fog.b), a: 1.0 }
}
