use crate::dfg_table::{DFG_TABLE, DFG_TABLE_SIZE};

pub(crate) struct DfgTexture {
    pub(crate) view: wgpu::TextureView,
}

impl DfgTexture {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let size = wgpu::Extent3d { width: DFG_TABLE_SIZE, height: DFG_TABLE_SIZE, depth_or_array_layers: 1 };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dfg table"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            texture.as_image_copy(),
            bytemuck::cast_slice(&DFG_TABLE),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(DFG_TABLE_SIZE * 4),
                rows_per_image: Some(DFG_TABLE_SIZE),
            },
            size,
        );

        Self { view: texture.create_view(&wgpu::TextureViewDescriptor::default()) }
    }
}
