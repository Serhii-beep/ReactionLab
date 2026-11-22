use crate::{FrameOutcome, GpuContext, GpuSetupError};

pub struct SceneSurface {
    surface: wgpu::Surface<'static>,
    configuration: wgpu::SurfaceConfiguration,
}

impl SceneSurface {
    pub fn new(
        surface: wgpu::Surface<'static>,
        gpu: &GpuContext,
        width: u32,
        height: u32,
    ) -> Result<Self, GpuSetupError> {
        let capabilities = surface.get_capabilities(&gpu.adapter);
        let format = capabilities
            .formats
            .iter()
            .copied()
            .find(|format| matches!(format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .ok_or(GpuSetupError::NoPlainSurfaceFormat)?;
        let largest_side = gpu.device.limits().max_texture_dimension_2d;
        let configuration = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: width.clamp(1, largest_side),
            height: height.clamp(1, largest_side),
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };

        surface.configure(&gpu.device, &configuration);

        Ok(Self { surface, configuration })
    }

    pub fn size(&self) -> (u32, u32) {
        (self.configuration.width, self.configuration.height)
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.configuration.format
    }

    pub fn resize(&mut self, gpu: &GpuContext, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        let largest_side = gpu.device.limits().max_texture_dimension_2d;

        self.configuration.width = width.min(largest_side);
        self.configuration.height = height.min(largest_side);
        self.surface.configure(&gpu.device, &self.configuration);
    }

    pub fn present(
        &self,
        gpu: &GpuContext,
        record: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView),
        before_present: impl FnOnce(),
    ) -> FrameOutcome {
        let (frame, suboptimal) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => (frame, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => (frame, true),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&gpu.device, &self.configuration);
                return FrameOutcome::Reconfigured;
            }
            wgpu::CurrentSurfaceTexture::Lost => return FrameOutcome::SurfaceLost,
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => return FrameOutcome::Skipped,
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        record(&mut encoder, &view);
        gpu.queue.submit([encoder.finish()]);
        before_present();
        gpu.queue.present(frame);

        if suboptimal {
            self.surface.configure(&gpu.device, &self.configuration);
            return FrameOutcome::Reconfigured;
        }

        FrameOutcome::Presented
    }
}
