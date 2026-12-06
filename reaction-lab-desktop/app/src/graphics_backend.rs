use std::error::Error;
use std::sync::Arc;

use reaction_lab_render::GpuContext;
use reaction_lab_render::wgpu::{self, Backend, Backends};
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

pub(crate) struct GraphicsBackend;

impl GraphicsBackend {
    const INTEL_VENDOR: u32 = 0x8086;

    pub(crate) fn connect(
        event_loop: &ActiveEventLoop,
        window: &Arc<Window>,
    ) -> Result<(GpuContext, wgpu::Surface<'static>), Box<dyn Error>> {
        let (instance, surface) = Self::open(event_loop, window, None)?;
        let adapter = pollster::block_on(GpuContext::adapter(&instance, Some(&surface)))?;

        if Self::intel_on_vulkan(&adapter) {
            drop(adapter);
            drop(surface);
            drop(instance);

            return Self::connect_with(event_loop, window, Some(Backends::DX12))
                .or_else(|_| Self::connect_with(event_loop, window, None));
        }

        Ok((pollster::block_on(GpuContext::with_adapter(instance, adapter))?, surface))
    }

    fn connect_with(
        event_loop: &ActiveEventLoop,
        window: &Arc<Window>,
        backends: Option<Backends>,
    ) -> Result<(GpuContext, wgpu::Surface<'static>), Box<dyn Error>> {
        let (instance, surface) = Self::open(event_loop, window, backends)?;
        let adapter = pollster::block_on(GpuContext::adapter(&instance, Some(&surface)))?;

        Ok((pollster::block_on(GpuContext::with_adapter(instance, adapter))?, surface))
    }

    fn open(
        event_loop: &ActiveEventLoop,
        window: &Arc<Window>,
        backends: Option<Backends>,
    ) -> Result<(wgpu::Instance, wgpu::Surface<'static>), wgpu::CreateSurfaceError> {
        let descriptor =
            wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(event_loop.owned_display_handle()));
        let instance = wgpu::Instance::new(match backends {
            Some(backends) => wgpu::InstanceDescriptor { backends, ..descriptor },
            None => descriptor,
        });
        let surface = instance.create_surface(Arc::clone(window))?;

        Ok((instance, surface))
    }

    fn intel_on_vulkan(adapter: &wgpu::Adapter) -> bool {
        let info = adapter.get_info();

        cfg!(windows)
            && Backends::from_env().is_none()
            && info.vendor == Self::INTEL_VENDOR
            && info.backend == Backend::Vulkan
    }
}
