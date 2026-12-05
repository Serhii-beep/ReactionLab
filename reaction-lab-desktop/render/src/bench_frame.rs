use glam::{Mat4, Vec4};
use wgpu::Color;

use crate::Look;
use crate::lighting_rig::LightingRig;
use crate::reaction_light::ReactionLight;
use crate::reaction_lights::ReactionLights;
use crate::scene_camera::SceneCamera;
use crate::shadow_map::ShadowMap;
use crate::srgb::srgb_encode;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct BenchFrame {
    view_projection: Mat4,
    projection: Mat4,
    inverse_projection: Mat4,
    view: Mat4,
    inverse_view: Mat4,
    shadow_matrix: Mat4,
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
    shadow: Vec4,
    render_size: Vec4,
    reaction_light_count: Vec4,
    reaction_light_spheres: [Vec4; ReactionLights::MAX_LIGHTS],
    reaction_light_radiances: [Vec4; ReactionLights::MAX_LIGHTS],
}

impl BenchFrame {
    pub(crate) fn new(
        camera: &SceneCamera,
        look: &Look,
        stage_scale: f64,
        display_referred: bool,
        shadow_extent: f64,
        render_size: (u32, u32),
    ) -> Self {
        let fog_color = if display_referred { encoded(look.fog.color) } else { radiance(look.fog.color, 1.0) };
        let view = camera.view();
        let projection = camera.projection();

        Self {
            view_projection: camera.view_projection(),
            projection: projection.as_mat4(),
            inverse_projection: projection.inverse().as_mat4(),
            view: view.as_mat4(),
            inverse_view: view.inverse().as_mat4(),
            shadow_matrix: ShadowMap::lookup_matrix(shadow_extent),
            camera_position: camera.position().as_vec3().extend(1.0),
            camera_forward: camera.forward().as_vec3().extend(0.0),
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
            shadow: Vec4::new(
                ShadowMap::BIAS,
                ShadowMap::NORMAL_BIAS,
                ShadowMap::RADIUS_TEXELS,
                look.shadow_intensity as f32,
            ),
            render_size: Vec4::new(render_size.0 as f32, render_size.1 as f32, 0.0, 0.0),
            reaction_light_count: Vec4::ZERO,
            reaction_light_spheres: [Vec4::ZERO; ReactionLights::MAX_LIGHTS],
            reaction_light_radiances: [Vec4::ZERO; ReactionLights::MAX_LIGHTS],
        }
    }

    pub(crate) fn expose(&mut self, exposure: f64) {
        self.exposure.x = exposure as f32;
    }

    pub(crate) fn light_reactions(&mut self, lights: &[ReactionLight]) {
        self.reaction_light_count.x = lights.len() as f32;

        for (index, light) in lights.iter().enumerate() {
            self.reaction_light_spheres[index] = light.sphere_vector();
            self.reaction_light_radiances[index] = light.radiance_vector();
        }
    }
}

fn encoded(color: Color) -> Vec4 {
    Vec4::new(srgb_encode(color.r) as f32, srgb_encode(color.g) as f32, srgb_encode(color.b) as f32, 1.0)
}

fn radiance(color: Color, intensity: f64) -> Vec4 {
    Vec4::new((color.r * intensity) as f32, (color.g * intensity) as f32, (color.b * intensity) as f32, 1.0)
}
