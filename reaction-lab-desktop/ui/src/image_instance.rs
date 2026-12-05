#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct ImageInstance {
    pub(crate) rect: [f32; 4],
    pub(crate) clip: [f32; 4],
    pub(crate) tint: [f32; 4],
}

impl ImageInstance {
    pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
}
