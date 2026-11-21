pub(crate) struct FrameTargets {
    pub(crate) scene_color: wgpu::TextureView,
    pub(crate) scene_resolve: wgpu::TextureView,
    pub(crate) scene_depth: wgpu::TextureView,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl FrameTargets {
    pub(crate) const SAMPLE_COUNT: u32 = 4;
    pub(crate) const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
    pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

    pub(crate) fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let target = |label, format, sample_count, usage| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };

        Self {
            scene_color: target(
                "scene color",
                Self::COLOR_FORMAT,
                Self::SAMPLE_COUNT,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            ),
            scene_resolve: target(
                "scene resolve",
                Self::COLOR_FORMAT,
                1,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            ),
            scene_depth: target(
                "scene depth",
                Self::DEPTH_FORMAT,
                Self::SAMPLE_COUNT,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            ),
            width,
            height,
        }
    }

    pub(crate) fn aspect(&self) -> f64 {
        f64::from(self.width) / f64::from(self.height)
    }
}
