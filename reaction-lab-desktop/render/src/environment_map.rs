use glam::dcamera::rh::proj::directx::perspective;
use glam::dcamera::rh::view::look_at_mat4;
use glam::{DVec3, Vec4};
use wgpu::util::DeviceExt;

use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::room_scene::RoomScene;

pub(crate) struct EnvironmentMap {
    pub(crate) atlas: wgpu::TextureView,
}

impl EnvironmentMap {
    const CUBE_SIZE: u32 = 256;
    const LOD_MAX: u32 = 8;
    const LOD_MIN: u32 = 4;
    const EXTRA_LODS: u32 = 6;
    const ATLAS_WIDTH: u32 = 768;
    const ATLAS_HEIGHT: u32 = 1024;
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
    const FILTERABLE: wgpu::TextureSampleType = wgpu::TextureSampleType::Float { filterable: true };
    const SCENE_BLUR_SIGMA: f64 = 0.04;
    const MAX_BLUR_SAMPLES: usize = 20;
    const DYNAMIC_OFFSET_STRIDE: u32 = 256;

    pub(crate) fn room(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        dfg_table: &wgpu::TextureView,
        linear_sampler: &wgpu::Sampler,
    ) -> Self {
        let atlas = Self::create_atlas(device, "environment atlas");
        let ping_pong = Self::create_atlas(device, "environment ping-pong");
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        Self::render_room(device, &mut encoder, &atlas, dfg_table, linear_sampler);
        Self::prefilter(device, &mut encoder, &atlas, &ping_pong, linear_sampler);
        queue.submit([encoder.finish()]);

        Self { atlas }
    }

    fn create_atlas(device: &wgpu::Device, label: &str) -> wgpu::TextureView {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: Self::ATLAS_WIDTH, height: Self::ATLAS_HEIGHT, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: Self::FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default())
    }

    fn render_room(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        atlas: &wgpu::TextureView,
        dfg_table: &wgpu::TextureView,
        linear_sampler: &wgpu::Sampler,
    ) {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("room"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX, true),
                uniform_entry(1, wgpu::ShaderStages::VERTEX_FRAGMENT, false),
                texture_entry(2, Self::FILTERABLE),
                sampler_entry(3, wgpu::SamplerBindingType::Filtering),
            ],
        });
        let face_cameras = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("room face cameras"),
            contents: &Self::face_camera_slots(),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let scene = RoomScene::new();
        let scene_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("room scene"),
            contents: bytemuck::bytes_of(&scene),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("room"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &face_cameras,
                        offset: 0,
                        size: wgpu::BufferSize::new(64),
                    }),
                },
                wgpu::BindGroupEntry { binding: 1, resource: scene_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(dfg_table) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(linear_sampler) },
            ],
        });
        let pipeline = Self::room_pipeline(device, &layout);
        let (box_vertices, box_indices) = unit_box();
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("room box vertices"),
            contents: bytemuck::cast_slice(&box_vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("room box indices"),
            contents: bytemuck::cast_slice(&box_indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let depth = Self::room_depth(device);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("room faces"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: atlas,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            ..Default::default()
        });

        pass.set_pipeline(&pipeline);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);

        for face in 0..6u32 {
            let size = Self::CUBE_SIZE;
            let bottom = if face > 2 { size } else { 0 };

            set_webgl_viewport(&mut pass, (face % 3) * size, bottom, size, size);
            pass.set_bind_group(0, &bind_group, &[face * Self::DYNAMIC_OFFSET_STRIDE]);
            pass.draw_indexed(0..box_indices.len() as u32, 0, 0..scene.object_count());
        }
    }

    fn room_pipeline(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("room"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(include_str!("shaders/physical_lighting.wgsl"), include_str!("shaders/room.wgsl")).into(),
            ),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("room"),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("room"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 24,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(Self::FORMAT.into())],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    fn room_depth(device: &wgpu::Device) -> wgpu::TextureView {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("room depth"),
                size: wgpu::Extent3d { width: Self::ATLAS_WIDTH, height: Self::ATLAS_HEIGHT, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default())
    }

    fn face_camera_slots() -> Vec<u8> {
        let projection = perspective(90f64.to_radians(), 1.0, 0.1, 100.0);
        let faces = [
            (DVec3::X, DVec3::Y),
            (DVec3::Y, DVec3::NEG_Z),
            (DVec3::Z, DVec3::Y),
            (DVec3::NEG_X, DVec3::Y),
            (DVec3::NEG_Y, DVec3::Z),
            (DVec3::NEG_Z, DVec3::Y),
        ];

        faces
            .into_iter()
            .flat_map(|(forward, up)| {
                let face_camera = (projection * look_at_mat4(DVec3::ZERO, forward, up)).as_mat4();

                Self::dynamic_slot(bytemuck::bytes_of(&face_camera))
            })
            .collect()
    }

    fn prefilter(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        atlas: &wgpu::TextureView,
        ping_pong: &wgpu::TextureView,
        linear_sampler: &wgpu::Sampler,
    ) {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pmrem"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(include_str!("shaders/cube_uv.wgsl"), include_str!("shaders/pmrem.wgsl")).into(),
            ),
        });
        let source_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("pmrem source"),
            entries: &[texture_entry(0, Self::FILTERABLE), sampler_entry(1, wgpu::SamplerBindingType::Filtering)],
        });
        let blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("pmrem blur"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::FRAGMENT, true)],
        });
        let ggx_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("pmrem ggx"),
            entries: &[uniform_entry(1, wgpu::ShaderStages::FRAGMENT, true)],
        });
        let source = |view: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("pmrem source"),
                layout: &source_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(linear_sampler) },
                ],
            })
        };
        let settings = |layout: &wgpu::BindGroupLayout, binding: u32, label: &str, contents: &[u8]| {
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage: wgpu::BufferUsages::UNIFORM,
            });

            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &buffer,
                        offset: 0,
                        size: wgpu::BufferSize::new(128),
                    }),
                }],
            })
        };
        let lod_count = Self::LOD_MAX - Self::LOD_MIN + 1 + Self::EXTRA_LODS;
        let atlas_source = source(atlas);
        let ping_pong_source = source(ping_pong);
        let blur_group = settings(&blur_layout, 0, "pmrem blur settings", &Self::blur_settings());
        let ggx_group = settings(&ggx_layout, 1, "pmrem ggx settings", &Self::ggx_settings(lod_count));
        let blur_pipeline = plane_pipeline(device, &shader, &source_layout, &blur_layout, "blur_main");
        let ggx_pipeline = plane_pipeline(device, &shader, &source_layout, &ggx_layout, "ggx_main");
        let planes: Vec<wgpu::Buffer> = (0..lod_count)
            .map(|lod| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("pmrem plane"),
                    contents: bytemuck::cast_slice(&plane_vertices(Self::size_of_lod(lod))),
                    usage: wgpu::BufferUsages::VERTEX,
                })
            })
            .collect();
        let mut draw = |pipeline: &wgpu::RenderPipeline,
                        target: &wgpu::TextureView,
                        source: &wgpu::BindGroup,
                        settings: &wgpu::BindGroup,
                        slot: u32,
                        lod: u32| {
            let size = Self::size_of_lod(lod);
            let extra_column =
                if lod > Self::LOD_MAX - Self::LOD_MIN { lod + Self::LOD_MIN - Self::LOD_MAX } else { 0 };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pmrem"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });

            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, source, &[]);
            pass.set_bind_group(1, settings, &[slot * Self::DYNAMIC_OFFSET_STRIDE]);
            pass.set_vertex_buffer(0, planes[lod as usize].slice(..));
            set_webgl_viewport(&mut pass, 3 * size * extra_column, 4 * (Self::CUBE_SIZE - size), 3 * size, 2 * size);
            pass.draw(0..36, 0..1);
        };

        draw(&blur_pipeline, ping_pong, &atlas_source, &blur_group, 0, 0);
        draw(&blur_pipeline, atlas, &ping_pong_source, &blur_group, 1, 0);

        for lod in 1..lod_count {
            draw(&ggx_pipeline, ping_pong, &atlas_source, &ggx_group, 2 * (lod - 1), lod);
            draw(&ggx_pipeline, atlas, &ping_pong_source, &ggx_group, 2 * (lod - 1) + 1, lod);
        }
    }

    fn size_of_lod(lod: u32) -> u32 {
        1 << Self::LOD_MAX.saturating_sub(lod).max(Self::LOD_MIN)
    }

    fn blur_settings() -> Vec<u8> {
        let pixels = f64::from(Self::CUBE_SIZE - 1);
        let radians_per_pixel = std::f64::consts::PI / (2.0 * pixels);
        let sigma_pixels = Self::SCENE_BLUR_SIGMA / radians_per_pixel;
        let sample_count = 1 + (3.0 * sigma_pixels).floor() as usize;
        let mut weights = [0.0f64; Self::MAX_BLUR_SAMPLES];
        let mut sum = 0.0;

        for (index, weight) in weights.iter_mut().enumerate() {
            let offset = index as f64 / sigma_pixels;
            *weight = (-offset * offset / 2.0).exp();

            if index == 0 {
                sum += *weight;
            } else if index < sample_count {
                sum += 2.0 * *weight;
            }
        }

        [1.0f32, 0.0]
            .iter()
            .flat_map(|&latitudinal| {
                let mut settings: Vec<f32> = weights.iter().map(|weight| (weight / sum) as f32).collect();
                settings.extend([0.0, 1.0, 0.0, 0.0]);
                settings.extend([sample_count as f32, latitudinal, radians_per_pixel as f32, Self::LOD_MAX as f32]);

                Self::dynamic_slot(bytemuck::cast_slice(&settings))
            })
            .collect()
    }

    fn ggx_settings(lod_count: u32) -> Vec<u8> {
        let roughest_lod = f64::from(lod_count - 1);

        (1..lod_count)
            .flat_map(|lod_out| {
                let lod_in = lod_out - 1;
                let target_roughness = f64::from(lod_out) / roughest_lod;
                let source_roughness = f64::from(lod_in) / roughest_lod;
                let incremental = (target_roughness * target_roughness - source_roughness * source_roughness).sqrt();
                let adjusted = incremental * (target_roughness * 1.25);
                let filter = Vec4::new(adjusted as f32, Self::LOD_MAX as f32 - lod_in as f32, 0.0, 0.0);
                let copy = Vec4::new(0.0, Self::LOD_MAX as f32 - lod_out as f32, 0.0, 0.0);

                [filter, copy].into_iter().flat_map(|settings| Self::dynamic_slot(bytemuck::bytes_of(&settings)))
            })
            .collect()
    }

    fn dynamic_slot(bytes: &[u8]) -> Vec<u8> {
        let mut slot = bytes.to_vec();

        slot.resize(Self::DYNAMIC_OFFSET_STRIDE as usize, 0);
        slot
    }
}

fn set_webgl_viewport(pass: &mut wgpu::RenderPass<'_>, left: u32, bottom: u32, width: u32, height: u32) {
    let top = EnvironmentMap::ATLAS_HEIGHT - bottom - height;

    pass.set_viewport(left as f32, top as f32, width as f32, height as f32, 0.0, 1.0);
}

fn plane_vertices(size: u32) -> Vec<[f32; 6]> {
    let texel = 1.0 / (size as f32 - 2.0);
    let low = -texel;
    let high = 1.0 + texel;
    let uvs = [[low, low], [high, low], [high, high], [low, low], [high, high], [low, high]];

    (0..6u32)
        .flat_map(|face| {
            let left = (face % 3) as f32 * 2.0 / 3.0 - 1.0;
            let bottom = if face > 2 { 0.0 } else { -1.0 };
            let right = left + 2.0 / 3.0;
            let top = bottom + 1.0;
            let corners = [[left, bottom], [right, bottom], [right, top], [left, bottom], [right, top], [left, top]];

            corners.into_iter().zip(uvs).map(move |(corner, uv)| [corner[0], corner[1], 0.0, uv[0], uv[1], face as f32])
        })
        .collect()
}

fn plane_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    source_layout: &wgpu::BindGroupLayout,
    settings_layout: &wgpu::BindGroupLayout,
    fragment_entry: &str,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("pmrem"),
        bind_group_layouts: &[Some(source_layout), Some(settings_layout)],
        immediate_size: 0,
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pmrem"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vertex_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 24,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32],
            })],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment_entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(EnvironmentMap::FORMAT.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn unit_box() -> (Vec<[f32; 6]>, Vec<u16>) {
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ];
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for (normal, across, up) in faces {
        let first = vertices.len() as u16;

        for (side, height) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            let corner = [0, 1, 2].map(|axis| normal[axis] * 0.5 + across[axis] * side + up[axis] * height);
            vertices.push([corner[0], corner[1], corner[2], normal[0], normal[1], normal[2]]);
        }

        indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    (vertices, indices)
}
