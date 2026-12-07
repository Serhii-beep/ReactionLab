use std::ops::Deref;

pub(crate) struct RenderTarget {
    view: wgpu::TextureView,
}

impl RenderTarget {
    pub(crate) fn of(texture: &wgpu::Texture) -> Self {
        Self { view: texture.create_view(&wgpu::TextureViewDescriptor::default()) }
    }
}

impl Deref for RenderTarget {
    type Target = wgpu::TextureView;

    fn deref(&self) -> &wgpu::TextureView {
        &self.view
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for RenderTarget {
    fn drop(&mut self) {
        self.view.texture().destroy();
    }
}

pub(crate) fn render_target(
    device: &wgpu::Device,
    label: &str,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    sample_count: u32,
) -> RenderTarget {
    let usage = if sample_count > 1 && !format.is_depth_stencil_format() {
        wgpu::TextureUsages::RENDER_ATTACHMENT
    } else {
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
    };

    RenderTarget::of(&device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    }))
}
