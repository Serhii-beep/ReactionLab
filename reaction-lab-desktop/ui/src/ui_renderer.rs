use crate::backdrop_blur::BackdropBlur;
use crate::draw_list::DrawList;
use crate::frame_setup::FrameSetup;
use crate::icon_instance::IconInstance;
use crate::instance_list::InstanceList;
use crate::layer_draw::LayerDraw;
use crate::mask_atlas::MaskAtlas;
use crate::rect_instance::RectInstance;
use crate::shadow_instance::ShadowInstance;
use crate::ui_frame_uniform::UiFrameUniform;
use crate::ui_rect::UiRect;

pub(crate) struct UiRenderer {
    rect_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    icon_pipeline: wgpu::RenderPipeline,
    frame_layout: wgpu::BindGroupLayout,
    frame_uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    blank_backdrop: wgpu::TextureView,
    frame_bind_group: Option<wgpu::BindGroup>,
    rects: InstanceList,
    shadows: InstanceList,
    icons: InstanceList,
    pub(crate) mask_atlas: MaskAtlas,
    backdrop: BackdropBlur,
    blur_needed: bool,
    layers: Vec<LayerDraw>,
}

impl UiRenderer {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui frame"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                Self::texture_entry(1, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                Self::texture_entry(3, false),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui"),
            bind_group_layouts: &[Some(&frame_layout)],
            immediate_size: 0,
        });
        let pipeline = |label: &str, source: &str, attributes: &[wgpu::VertexAttribute], stride: usize| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl([include_str!("shaders/ui_frame.wgsl"), source].concat().into()),
            });

            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vertex_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: stride as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes,
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fragment_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let blank_backdrop = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("ui blank backdrop"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            rect_pipeline: pipeline(
                "ui rects",
                include_str!("shaders/ui_rect.wgsl"),
                &RectInstance::ATTRIBUTES,
                size_of::<RectInstance>(),
            ),
            shadow_pipeline: pipeline(
                "ui shadows",
                include_str!("shaders/ui_shadow.wgsl"),
                &ShadowInstance::ATTRIBUTES,
                size_of::<ShadowInstance>(),
            ),
            icon_pipeline: pipeline(
                "ui icons",
                include_str!("shaders/ui_icon.wgsl"),
                &IconInstance::ATTRIBUTES,
                size_of::<IconInstance>(),
            ),
            frame_uniform: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ui frame"),
                size: size_of::<UiFrameUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            frame_layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("ui"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            blank_backdrop,
            frame_bind_group: None,
            rects: InstanceList::new(device, "ui rects"),
            shadows: InstanceList::new(device, "ui shadows"),
            icons: InstanceList::new(device, "ui icons"),
            mask_atlas: MaskAtlas::new(device),
            backdrop: BackdropBlur::new(device),
            blur_needed: false,
            layers: Vec::new(),
        }
    }

    pub(crate) fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, list: DrawList, setup: FrameSetup) {
        let DrawList { shadows, rects, icons, glass } = list;
        let FrameSetup { surface_size, backdrop, page_color } = setup;
        let mut shadow_bytes: Vec<ShadowInstance> = Vec::new();
        let mut rect_bytes: Vec<RectInstance> = Vec::new();
        let mut icon_bytes: Vec<IconInstance> = Vec::new();

        self.layers.clear();

        for ((layer_shadows, layer_rects), layer_icons) in shadows.into_iter().zip(rects).zip(icons) {
            let shadow_start = shadow_bytes.len() as u32;
            let rect_start = rect_bytes.len() as u32;
            let icon_start = icon_bytes.len() as u32;

            shadow_bytes.extend(layer_shadows);
            rect_bytes.extend(layer_rects);
            icon_bytes.extend(layer_icons);
            self.layers.push(LayerDraw {
                shadows: shadow_start..shadow_bytes.len() as u32,
                rects: rect_start..rect_bytes.len() as u32,
                icons: icon_start..icon_bytes.len() as u32,
            });
        }

        self.shadows.write(device, queue, bytemuck::cast_slice(&shadow_bytes));
        self.rects.write(device, queue, bytemuck::cast_slice(&rect_bytes));
        self.icons.write(device, queue, bytemuck::cast_slice(&icon_bytes));

        self.blur_needed = glass && backdrop.is_some();

        match backdrop.filter(|_| glass) {
            Some((placement, scale, background)) => self.backdrop.prepare(device, queue, placement, scale, background),
            None => self.backdrop.release(),
        }

        let backdrop_rect = backdrop.map_or(UiRect::default(), |(placement, _, _)| placement);
        let uniform = UiFrameUniform {
            viewport: [surface_size.0 as f32, surface_size.1 as f32, 0.0, 0.0],
            backdrop_rect: [
                backdrop_rect.left,
                backdrop_rect.top,
                backdrop_rect.width.max(1.0),
                backdrop_rect.height.max(1.0),
            ],
            page_color: page_color.to_array(),
            backdrop_flags: [if self.blur_needed { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0],
        };

        queue.write_buffer(&self.frame_uniform, 0, bytemuck::bytes_of(&uniform));
        self.frame_bind_group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui frame"),
            layout: &self.frame_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.frame_uniform.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(
                        self.backdrop.blurred().unwrap_or(&self.blank_backdrop),
                    ),
                },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&self.mask_atlas.view),
                },
            ],
        }));
    }

    pub(crate) fn render(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        backdrop_source: Option<&wgpu::TextureView>,
    ) {
        if self.blur_needed
            && let Some(source) = backdrop_source
        {
            self.backdrop.draw(device, encoder, source);
        }

        let Some(frame_bind_group) = &self.frame_bind_group else {
            return;
        };

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });

            pass.set_bind_group(0, frame_bind_group, &[]);

            for draw in &self.layers {
                if !draw.shadows.is_empty() {
                    pass.set_pipeline(&self.shadow_pipeline);
                    pass.set_vertex_buffer(0, self.shadows.buffer().slice(..));
                    pass.draw(0..4, draw.shadows.clone());
                }

                if !draw.rects.is_empty() {
                    pass.set_pipeline(&self.rect_pipeline);
                    pass.set_vertex_buffer(0, self.rects.buffer().slice(..));
                    pass.draw(0..4, draw.rects.clone());
                }

                if !draw.icons.is_empty() {
                    pass.set_pipeline(&self.icon_pipeline);
                    pass.set_vertex_buffer(0, self.icons.buffer().slice(..));
                    pass.draw(0..4, draw.icons.clone());
                }
            }
        }
    }

    fn texture_entry(binding: u32, filterable: bool) -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        }
    }
}
