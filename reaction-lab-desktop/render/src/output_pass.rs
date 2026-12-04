use glam::Vec4;

use crate::fullscreen_pass::{cleared, draw_fullscreen, fullscreen_pipeline};
use crate::layout_entries::{texture_entry, uniform_entry};

pub(crate) struct OutputPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    settings: wgpu::Buffer,
    bind_group: Option<wgpu::BindGroup>,
}

impl OutputPass {
    const VIGNETTE_OFFSET: f32 = 0.35;

    pub(crate) fn new(device: &wgpu::Device, canvas_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("output"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    include_str!("shaders/fullscreen.wgsl"),
                    include_str!("shaders/webgl_space.wgsl"),
                    include_str!("shaders/tone_mapping.wgsl"),
                    include_str!("shaders/output.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("output"),
            entries: &[
                texture_entry(0, wgpu::TextureSampleType::Float { filterable: false }),
                uniform_entry(1, wgpu::ShaderStages::FRAGMENT, false),
            ],
        });
        let pipeline =
            fullscreen_pipeline(device, &shader, "fragment_main", &layout, &[Some(canvas_format.into())], &[]);
        let settings = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("output settings"),
            size: size_of::<[Vec4; 2]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self { pipeline, layout, settings, bind_group: None }
    }

    pub(crate) fn bind_scene(&mut self, device: &wgpu::Device, scene: &wgpu::TextureView) {
        self.bind_group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("output"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(scene) },
                wgpu::BindGroupEntry { binding: 1, resource: self.settings.as_entire_binding() },
            ],
        }));
    }

    pub(crate) fn release(&mut self) {
        self.bind_group = None;
    }

    pub(crate) fn write_settings(&self, queue: &wgpu::Queue, width: u32, height: u32, exposure: f64, vignette: f64) {
        let settings = [
            Vec4::new(width as f32, height as f32, 0.0, 0.0),
            Vec4::new(exposure as f32, vignette as f32, Self::VIGNETTE_OFFSET, 0.0),
        ];

        queue.write_buffer(&self.settings, 0, bytemuck::cast_slice(&settings));
    }

    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, canvas: &wgpu::TextureView) {
        if let Some(bind_group) = &self.bind_group {
            draw_fullscreen(
                encoder,
                "output",
                &[cleared(canvas, wgpu::Color::TRANSPARENT)],
                &self.pipeline,
                bind_group,
                None,
            );
        }
    }
}
