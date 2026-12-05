use glam::DVec3;
use wgpu::Color;

use crate::Phase;
use crate::atom_finish::AtomFinish;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct SphereInstance {
    center_radius: [f32; 4],
    color_roughness: [f32; 4],
    clearcoat_emissive: [f32; 2],
    glow: [f32; 3],
}

impl SphereInstance {
    pub(crate) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x2, 3 => Float32x3],
    };

    pub(crate) fn new(center: DVec3, radius: f64, color: Color, phase: Phase, glow: [f64; 3]) -> Self {
        let finish = AtomFinish::of(phase);

        Self {
            center_radius: [center.x as f32, center.y as f32, center.z as f32, radius as f32],
            color_roughness: [color.r as f32, color.g as f32, color.b as f32, finish.roughness as f32],
            clearcoat_emissive: [finish.clearcoat as f32, finish.emissive as f32],
            glow: glow.map(|channel| channel as f32),
        }
    }
}
