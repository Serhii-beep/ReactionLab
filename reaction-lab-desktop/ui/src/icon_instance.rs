#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct IconInstance {
    pub(crate) rect: [f32; 4],
    pub(crate) atlas_origin: [f32; 4],
    pub(crate) color: [f32; 4],
    pub(crate) clip: [f32; 4],
}

impl IconInstance {
    pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
        wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
}
