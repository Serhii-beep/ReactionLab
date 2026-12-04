use glam::{Mat4, Vec4};
use wgpu::Color;

use crate::Look;
use crate::lighting_rig::LightingRig;
use crate::scene_camera::SceneCamera;
use crate::srgb::srgb_encode;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct BenchFrame {
    view_projection: Mat4,
    camera_position: Vec4,
    camera_forward: Vec4,
    key_direction: Vec4,
    key_radiance: Vec4,
    rim_direction: Vec4,
    rim_radiance: Vec4,
    fill_sky_radiance: Vec4,
    fill_ground_radiance: Vec4,
    fog_color: Vec4,
    fog_near_far: Vec4,
    environment_intensity: Vec4,
    stage_scale: Vec4,
    exposure: Vec4,
}

impl BenchFrame {
    pub(crate) fn new(camera: &SceneCamera, look: &Look, stage_scale: f64, display_referred: bool) -> Self {
        let fog_color = if display_referred { encoded(look.fog.color) } else { radiance(look.fog.color, 1.0) };

        Self {
            view_projection: camera.view_projection(),
            camera_position: camera.position().extend(1.0),
            camera_forward: camera.forward().extend(0.0),
            key_direction: LightingRig::key_direction().extend(0.0),
            key_radiance: radiance(look.key.color, look.key.intensity),
            rim_direction: LightingRig::rim_direction().extend(0.0),
            rim_radiance: radiance(look.rim.color, look.rim.intensity),
            fill_sky_radiance: radiance(look.fill.sky, look.fill.intensity),
            fill_ground_radiance: radiance(look.fill.ground, look.fill.intensity),
            fog_color,
            fog_near_far: Vec4::new(
                (look.fog.near * stage_scale) as f32,
                (look.fog.far * stage_scale) as f32,
                0.0,
                0.0,
            ),
            environment_intensity: Vec4::new(look.environment_intensity as f32, 0.0, 0.0, 0.0),
            stage_scale: Vec4::new(stage_scale as f32, 0.0, 0.0, 0.0),
            exposure: Vec4::new(look.exposure as f32, 0.0, 0.0, 0.0),
        }
    }
}

fn encoded(color: Color) -> Vec4 {
    Vec4::new(srgb_encode(color.r) as f32, srgb_encode(color.g) as f32, srgb_encode(color.b) as f32, 1.0)
}

fn radiance(color: Color, intensity: f64) -> Vec4 {
    Vec4::new((color.r * intensity) as f32, (color.g * intensity) as f32, (color.b * intensity) as f32, 1.0)
}
