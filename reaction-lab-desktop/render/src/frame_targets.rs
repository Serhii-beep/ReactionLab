use crate::QualityTier;
use crate::depth_resolve::DepthResolve;
use crate::render_target::render_target;

pub(crate) struct FrameTargets {
    pub(crate) tier: QualityTier,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) scene_color: wgpu::TextureView,
    pub(crate) scene_resolve: wgpu::TextureView,
    pub(crate) scene_depth: wgpu::TextureView,
    pub(crate) depth: wgpu::TextureView,
    pub(crate) occluded: wgpu::TextureView,
    pub(crate) occluded_texture: wgpu::Texture,
    pub(crate) processed: wgpu::TextureView,
    pub(crate) canvas: wgpu::TextureView,
}

impl FrameTargets {
    pub(crate) const MULTISAMPLED: u32 = 4;
    pub(crate) const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
    pub(crate) const CANVAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

    pub(crate) fn new(device: &wgpu::Device, tier: QualityTier, width: u32, height: u32) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let post_processed = tier != QualityTier::Low;
        let target = |label, format, sample_count| render_target(device, label, width, height, format, sample_count);
        let unused = |label, format| render_target(device, label, 1, 1, format, 1);
        let occluded_size = if post_processed { (width, height) } else { (1, 1) };
        let occluded_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("occluded"),
            size: wgpu::Extent3d { width: occluded_size.0, height: occluded_size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::HDR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        Self {
            tier,
            width,
            height,
            scene_color: target("scene color", Self::scene_format(tier), Self::scene_samples(tier)),
            scene_resolve: if tier == QualityTier::High {
                target("scene resolve", Self::HDR_FORMAT, 1)
            } else {
                unused("scene resolve", Self::HDR_FORMAT)
            },
            scene_depth: target("scene depth", Self::DEPTH_FORMAT, Self::scene_samples(tier)),
            depth: if post_processed {
                target("depth", DepthResolve::FORMAT, 1)
            } else {
                unused("depth", DepthResolve::FORMAT)
            },
            occluded: occluded_texture.create_view(&wgpu::TextureViewDescriptor::default()),
            occluded_texture,
            processed: if post_processed {
                target("processed", Self::HDR_FORMAT, 1)
            } else {
                unused("processed", Self::HDR_FORMAT)
            },
            canvas: target("canvas", Self::CANVAS_FORMAT, 1),
        }
    }

    pub(crate) fn scene_samples(tier: QualityTier) -> u32 {
        if tier == QualityTier::Medium { 1 } else { Self::MULTISAMPLED }
    }

    pub(crate) fn scene_format(tier: QualityTier) -> wgpu::TextureFormat {
        if tier == QualityTier::Low { Self::CANVAS_FORMAT } else { Self::HDR_FORMAT }
    }

    pub(crate) fn resolved_scene(&self) -> &wgpu::TextureView {
        if self.tier == QualityTier::High { &self.scene_resolve } else { &self.scene_color }
    }

    pub(crate) fn color_attachment(&self) -> wgpu::RenderPassColorAttachment<'_> {
        let resolve_target = match self.tier {
            QualityTier::High => Some(&self.scene_resolve),
            QualityTier::Medium => None,
            QualityTier::Low => Some(&self.canvas),
        };
        let store = if resolve_target.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store };

        wgpu::RenderPassColorAttachment {
            view: &self.scene_color,
            depth_slice: None,
            resolve_target,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store },
        }
    }

    pub(crate) fn depth_attachment(&self) -> wgpu::RenderPassDepthStencilAttachment<'_> {
        let store = if self.tier == QualityTier::Low { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store };

        wgpu::RenderPassDepthStencilAttachment {
            view: &self.scene_depth,
            depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store }),
            stencil_ops: None,
        }
    }
}
