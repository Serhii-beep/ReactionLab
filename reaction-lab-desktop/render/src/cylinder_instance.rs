use glam::DMat4;
use wgpu::Color;

use crate::Phase;
use crate::atom_finish::AtomFinish;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct CylinderInstance {
    columns: [[f32; 3]; 4],
    color_roughness: [f32; 4],
    clearcoat_emissive: [f32; 2],
    glow: [f32; 3],
}

impl CylinderInstance {
    pub(crate) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Self>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![
            2 => Float32x3,
            3 => Float32x3,
            4 => Float32x3,
            5 => Float32x3,
            6 => Float32x4,
            7 => Float32x2,
            8 => Float32x3,
        ],
    };

    pub(crate) fn new(transform: DMat4, color: Color, phase: Phase, glow: [f64; 3]) -> Self {
        let finish = AtomFinish::of(phase);

        Self {
            columns: [
                transform.x_axis.truncate().as_vec3().to_array(),
                transform.y_axis.truncate().as_vec3().to_array(),
                transform.z_axis.truncate().as_vec3().to_array(),
                transform.w_axis.truncate().as_vec3().to_array(),
            ],
            color_roughness: [color.r as f32, color.g as f32, color.b as f32, finish.roughness as f32],
            clearcoat_emissive: [finish.clearcoat as f32, finish.emissive as f32],
            glow: glow.map(|channel| channel as f32),
        }
    }
}
