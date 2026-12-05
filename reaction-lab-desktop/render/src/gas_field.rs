pub(crate) struct GasField {
    pub(crate) texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
}

impl GasField {
    pub(crate) fn new(device: &wgpu::Device, label: &str, side: u32, format: wgpu::TextureFormat) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: side },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        Self { view: texture.create_view(&wgpu::TextureViewDescriptor::default()), texture }
    }

    pub(crate) fn copied(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) -> wgpu::Texture {
        let copy = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gas snapshot"),
            size: self.texture.size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: self.texture.format(),
            usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        encoder.copy_texture_to_texture(self.texture.as_image_copy(), copy.as_image_copy(), self.texture.size());

        copy
    }

    pub(crate) fn copy_from(&self, encoder: &mut wgpu::CommandEncoder, source: &wgpu::Texture) {
        encoder.copy_texture_to_texture(source.as_image_copy(), self.texture.as_image_copy(), self.texture.size());
    }
}
