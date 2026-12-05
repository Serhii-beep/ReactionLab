use wgpu::Color;

use crate::QualityTier;
use crate::glyph_instance::GlyphInstance;
use crate::glyph_run::GlyphRun;
use crate::instance_buffer::InstanceBuffer;
use crate::label_glyph_layouts::{LABEL_GLYPH_COUNT, LABEL_GLYPH_SIZE};
use crate::label_placement::LabelPlacement;
use crate::layout_entries::sampler_entry;
use crate::scene_camera::SceneCamera;
use crate::scene_pipeline::ScenePipeline;
use crate::shader_preludes::FLAT_SHADER_PRELUDE;
use crate::tier_pipelines::TierPipelines;

pub(crate) struct LabelGlyphs {
    fill_pipelines: TierPipelines,
    halo_pipelines: TierPipelines,
    fields_bind_group: wgpu::BindGroup,
    instances: InstanceBuffer,
    runs: Vec<GlyphRun>,
}

impl LabelGlyphs {
    const BLEND: wgpu::BlendState = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
    };

    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("label glyphs"),
            source: wgpu::ShaderSource::Wgsl([FLAT_SHADER_PRELUDE, include_str!("shaders/label.wgsl")].concat().into()),
        });
        let fields_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("label glyph fields"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                sampler_entry(1, wgpu::SamplerBindingType::Filtering),
            ],
        });
        let fields_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("label glyph fields"),
            layout: &fields_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&Self::glyph_fields(device, queue)),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&device.create_sampler(&wgpu::SamplerDescriptor {
                        label: Some("label glyph fields"),
                        mag_filter: wgpu::FilterMode::Linear,
                        min_filter: wgpu::FilterMode::Linear,
                        ..Default::default()
                    })),
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("label glyphs"),
            bind_group_layouts: &[Some(frame_layout), Some(&fields_layout)],
            immediate_size: 0,
        });
        let pipeline = |depth_write| ScenePipeline {
            label: "label glyphs",
            layout: &layout,
            shader: &shader,
            buffers: &[Some(GlyphInstance::LAYOUT)],
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_write,
            blend: Some(Self::BLEND),
        };
        let fill = pipeline(true);
        let halo = pipeline(false);

        Self {
            fill_pipelines: TierPipelines::new(|tier| fill.create(device, tier)),
            halo_pipelines: TierPipelines::new(|tier| halo.create(device, tier)),
            fields_bind_group,
            instances: InstanceBuffer::new(device, "label glyphs"),
            runs: Vec::new(),
        }
    }

    pub(crate) fn write(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        placements: &[LabelPlacement],
        camera: &SceneCamera,
    ) {
        let eye = camera.position();
        let forward = camera.forward();
        let mut back_to_front: Vec<&LabelPlacement> = placements.iter().collect();
        let mut instances = Vec::new();

        back_to_front
            .sort_by(|first, second| (second.origin - eye).dot(forward).total_cmp(&(first.origin - eye).dot(forward)));
        self.runs.clear();

        for placement in back_to_front {
            if let Some(halo) = &placement.halo {
                self.push_glyphs(&mut instances, placement, halo.width, halo.color, true);
            }

            self.push_glyphs(&mut instances, placement, 0.0, placement.color, false);
        }

        self.instances.write(device, queue, &instances);
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, frame_bind_group: &wgpu::BindGroup, tier: QualityTier) {
        if self.runs.is_empty() {
            return;
        }

        pass.set_bind_group(0, frame_bind_group, &[]);
        pass.set_bind_group(1, &self.fields_bind_group, &[]);
        pass.set_vertex_buffer(0, self.instances.buffer().slice(..));

        for run in &self.runs {
            let pipelines = if run.halo { &self.halo_pipelines } else { &self.fill_pipelines };

            pass.set_pipeline(pipelines.for_tier(tier));
            pass.draw(0..4, run.instances.clone());
        }
    }

    fn push_glyphs(
        &mut self,
        instances: &mut Vec<GlyphInstance>,
        placement: &LabelPlacement,
        edge_offset: f64,
        color: Color,
        halo: bool,
    ) {
        let start = instances.len() as u32;
        let font_size = placement.font_size as f32;

        for glyph in placement.layout.glyphs {
            instances.push(GlyphInstance {
                origin_layer: [
                    placement.origin.x as f32,
                    placement.origin.y as f32,
                    placement.origin.z as f32,
                    glyph.layer as f32,
                ],
                right_edge: [
                    placement.right.x as f32,
                    placement.right.y as f32,
                    placement.right.z as f32,
                    edge_offset as f32,
                ],
                up: [placement.up.x as f32, placement.up.y as f32, placement.up.z as f32, 0.0],
                bounds: glyph.bounds.map(|bound| bound * font_size),
                color: [color.r as f32, color.g as f32, color.b as f32, 1.0],
            });
        }

        let end = instances.len() as u32;

        match self.runs.last_mut() {
            Some(run) if run.halo == halo => run.instances.end = end,
            _ => self.runs.push(GlyphRun { instances: start..end, halo }),
        }
    }

    fn glyph_fields(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
        let size = wgpu::Extent3d {
            width: LABEL_GLYPH_SIZE,
            height: LABEL_GLYPH_SIZE,
            depth_or_array_layers: LABEL_GLYPH_COUNT,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("label glyph fields"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            texture.as_image_copy(),
            include_bytes!("../assets/label_glyphs.bin"),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(LABEL_GLYPH_SIZE),
                rows_per_image: Some(LABEL_GLYPH_SIZE),
            },
            size,
        );

        texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        })
    }
}
