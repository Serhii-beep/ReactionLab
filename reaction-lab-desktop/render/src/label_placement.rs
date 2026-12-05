use glam::DVec3;
use wgpu::Color;

use crate::label_glyph_layout::LabelGlyphLayout;
use crate::label_halo::LabelHalo;
use crate::scene_camera::SceneCamera;

pub(crate) struct LabelPlacement {
    pub(crate) layout: &'static LabelGlyphLayout,
    pub(crate) origin: DVec3,
    pub(crate) right: DVec3,
    pub(crate) up: DVec3,
    pub(crate) font_size: f64,
    pub(crate) color: Color,
    pub(crate) halo: Option<LabelHalo>,
}

impl LabelPlacement {
    pub(crate) fn facing(
        layout: &'static LabelGlyphLayout,
        origin: DVec3,
        camera: &SceneCamera,
        scale: f64,
        font_size: f64,
        color: Color,
        halo: Option<LabelHalo>,
    ) -> Self {
        let camera_up = camera.up();
        let mut toward = camera.position() - origin;

        if toward.length_squared() == 0.0 {
            toward.z = 1.0;
        }

        toward = toward.normalize();

        let mut right = camera_up.cross(toward);

        if right.length_squared() == 0.0 {
            if camera_up.z.abs() == 1.0 {
                toward.x += 0.0001;
            } else {
                toward.z += 0.0001;
            }

            toward = toward.normalize();
            right = camera_up.cross(toward);
        }

        right = right.normalize();

        Self { layout, origin, right: right * scale, up: toward.cross(right) * scale, font_size, color, halo }
    }
}
