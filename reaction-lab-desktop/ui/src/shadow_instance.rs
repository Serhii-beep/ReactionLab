#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct ShadowInstance {
    pub(crate) shadow_rect: [f32; 4],
    pub(crate) shadow_radii: [f32; 4],
    pub(crate) color: [f32; 4],
    pub(crate) clip: [f32; 4],
    pub(crate) hole_rect: [f32; 4],
    pub(crate) hole_radii: [f32; 4],
    pub(crate) blur: [f32; 4],
}

impl ShadowInstance {
    pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 7] = wgpu::vertex_attr_array![
        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4
    ];
}
