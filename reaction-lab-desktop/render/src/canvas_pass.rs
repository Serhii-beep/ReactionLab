use glam::Vec4;

use crate::BenchArea;
use crate::fullscreen_pass::{cleared, draw_fullscreen, fullscreen_pipeline};
use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::srgb::srgb_encode;

pub(crate) struct CanvasPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    settings: wgpu::Buffer,
    linear_sampler: wgpu::Sampler,
    bind_group: Option<wgpu::BindGroup>,
}

impl CanvasPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        linear_sampler: &wgpu::Sampler,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("canvas"),
            source: wgpu::ShaderSource::Wgsl(
                [include_str!("shaders/fullscreen.wgsl"), include_str!("shaders/canvas.wgsl")].concat().into(),
            ),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("canvas"),
            entries: &[
                texture_entry(0, wgpu::TextureSampleType::Float { filterable: true }),
                sampler_entry(1, wgpu::SamplerBindingType::Filtering),
                uniform_entry(2, wgpu::ShaderStages::FRAGMENT, false),
            ],
        });
        let pipeline =
            fullscreen_pipeline(device, &shader, "fragment_main", &layout, &[Some(surface_format.into())], &[]);
        let settings = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("canvas settings"),
            size: size_of::<[Vec4; 3]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self { pipeline, layout, settings, linear_sampler: linear_sampler.clone(), bind_group: None }
    }

    pub(crate) fn bind_canvas(&mut self, device: &wgpu::Device, canvas: &wgpu::TextureView) {
        self.bind_group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("canvas"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(canvas) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.linear_sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: self.settings.as_entire_binding() },
            ],
        }));
    }

    pub(crate) fn write_settings(&self, queue: &wgpu::Queue, area: BenchArea, background: wgpu::Color) {
        let settings = [
            Vec4::new(area.surface_width as f32, area.surface_height as f32, 0.0, 0.0),
            Vec4::new(0.0, area.top as f32, area.width() as f32, area.height() as f32),
            Vec4::new(
                srgb_encode(background.r) as f32,
                srgb_encode(background.g) as f32,
                srgb_encode(background.b) as f32,
                1.0,
            ),
        ];

        queue.write_buffer(&self.settings, 0, bytemuck::cast_slice(&settings));
    }

    pub(crate) fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        surface: &wgpu::TextureView,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        if let Some(bind_group) = &self.bind_group {
            draw_fullscreen(
                encoder,
                "canvas",
                &[cleared(surface, wgpu::Color::BLACK)],
                &self.pipeline,
                bind_group,
                timestamp_writes,
            );
        }
    }
}
