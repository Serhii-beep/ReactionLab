pub(crate) struct LookupTextures {
    pub(crate) blue_noise: wgpu::TextureView,
    pub(crate) smaa_area: wgpu::TextureView,
    pub(crate) smaa_search: wgpu::TextureView,
}

impl LookupTextures {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            blue_noise: Self::upload(
                device,
                queue,
                "blue_noise",
                include_bytes!("../assets/blue_noise.bin"),
                128,
                128,
                wgpu::TextureFormat::Rgba8Unorm,
            ),
            smaa_area: Self::upload(
                device,
                queue,
                "smaa area",
                include_bytes!("../assets/smaa_area.bin"),
                160,
                560,
                wgpu::TextureFormat::Rg8Unorm,
            ),
            smaa_search: Self::upload(
                device,
                queue,
                "smaa search",
                include_bytes!("../assets/smaa_search.bin"),
                64,
                16,
                wgpu::TextureFormat::R8Unorm,
            ),
        }
    }

    fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        label: &str,
        texels: &[u8],
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> wgpu::TextureView {
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            texture.as_image_copy(),
            texels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(texels.len() as u32 / height),
                rows_per_image: Some(height),
            },
            size,
        );

        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }
}
