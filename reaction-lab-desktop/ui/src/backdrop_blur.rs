use crate::rgba::Rgba;
use crate::ui_rect::UiRect;

pub(crate) struct BackdropBlur {
    reduce_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    settings: [wgpu::Buffer; 3],
    targets: Option<([wgpu::TextureView; 2], u32, u32)>,
}

impl BackdropBlur {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const REDUCTION: u32 = 4;
    const BLUR_CSS_PIXELS: f32 = 20.0;

    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui blur"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui_blur.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui blur"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui blur"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |entry_point: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry_point),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry_point),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(Self::FORMAT.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let settings = std::array::from_fn(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ui blur settings"),
                size: 48,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });

        Self {
            reduce_pipeline: pipeline("reduce_main"),
            blur_pipeline: pipeline("blur_main"),
            layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("ui blur"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            settings,
            targets: None,
        }
    }

    pub(crate) fn blurred(&self) -> Option<&wgpu::TextureView> {
        self.targets.as_ref().map(|(views, _, _)| &views[0])
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        placement: UiRect,
        scale: f32,
        background: Rgba,
    ) {
        let width = ((placement.width as u32) / Self::REDUCTION).max(1);
        let height = ((placement.height as u32) / Self::REDUCTION).max(1);

        if self
            .targets
            .as_ref()
            .is_none_or(|(_, known_width, known_height)| *known_width != width || *known_height != height)
        {
            let target = || {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("ui backdrop"),
                        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: Self::FORMAT,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    })
                    .create_view(&wgpu::TextureViewDescriptor::default())
            };

            self.targets = Some(([target(), target()], width, height));
        }

        let sigma = Self::BLUR_CSS_PIXELS * scale / Self::REDUCTION as f32;
        let size = [width as f32, height as f32, 0.0, 0.0];
        let background = background.to_array();
        let reduce = [size, [0.0, 0.0, width as f32, height as f32], background];
        let across = [size, [1.0, 0.0, sigma, 0.0], background];
        let down = [size, [0.0, 1.0, sigma, 0.0], background];

        for (buffer, settings) in self.settings.iter().zip([reduce, across, down]) {
            queue.write_buffer(buffer, 0, bytemuck::cast_slice(&settings));
        }
    }

    pub(crate) fn draw(&self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, source: &wgpu::TextureView) {
        let Some(([first, second], _, _)) = &self.targets else {
            return;
        };
        let steps = [
            (&self.reduce_pipeline, source, first, 0),
            (&self.blur_pipeline, first, second, 1),
            (&self.blur_pipeline, second, first, 2),
        ];

        for (pipeline, input, output, settings) in steps {
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ui blur"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.settings[settings].as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(input) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui blur"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });

            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    pub(crate) fn release(&mut self) {
        self.targets = None;
    }
}
