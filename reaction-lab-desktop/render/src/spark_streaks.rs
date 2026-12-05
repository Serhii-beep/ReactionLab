use glam::Vec4;

use crate::QualityTier;
use crate::compute_entries::{stage_texture_entry, storage_buffer_entry};
use crate::incandescence_table::IncandescenceTable;
use crate::layout_entries::uniform_entry;
use crate::scene_pipeline::ScenePipeline;
use crate::shader_preludes::FLAT_SHADER_PRELUDE;
use crate::spark_field::SparkField;
use crate::tier_pipelines::TierPipelines;

pub(crate) struct SparkStreaks {
    pipelines: TierPipelines,
    size: wgpu::Buffer,
    bind_groups: [wgpu::BindGroup; 2],
    count: u32,
}

impl SparkStreaks {
    const BLEND: wgpu::BlendState = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    };

    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame_layout: &wgpu::BindGroupLayout,
        field: &SparkField,
    ) -> Self {
        let vertex_fragment = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("spark streaks"),
            entries: &[
                uniform_entry(0, vertex_fragment, false),
                storage_buffer_entry(1, wgpu::ShaderStages::VERTEX, true),
                storage_buffer_entry(2, wgpu::ShaderStages::VERTEX, true),
                stage_texture_entry(3, vertex_fragment, wgpu::TextureSampleType::Float { filterable: false }),
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("spark streaks"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    FLAT_SHADER_PRELUDE,
                    include_str!("shaders/spark_types.wgsl"),
                    include_str!("shaders/incandescence.wgsl"),
                    include_str!("shaders/spark_streak.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("spark streaks"),
            bind_group_layouts: &[Some(frame_layout), Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = ScenePipeline {
            label: "spark streaks",
            layout: &pipeline_layout,
            shader: &shader,
            buffers: &[],
            primitive: wgpu::PrimitiveState::default(),
            depth_write: false,
            blend: Some(Self::BLEND),
        };
        let size = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("spark streak size"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let incandescence = IncandescenceTable::new(device, queue, 1.0);
        let bind_groups = std::array::from_fn(|current| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("spark streaks"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: size.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: field.states()[current].as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 2, resource: field.launches().as_entire_binding() },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&incandescence.view),
                    },
                ],
            })
        });

        Self { pipelines: TierPipelines::new(|tier| pipeline.create(device, tier)), size, bind_groups, count: 0 }
    }

    pub(crate) fn show(&mut self, count: u32) {
        self.count = count;
    }

    pub(crate) fn write_size(&self, queue: &wgpu::Queue, width: u32, height: u32, pixel_ratio: f64) {
        queue.write_buffer(
            &self.size,
            0,
            bytemuck::bytes_of(&Vec4::new(width as f32, height as f32, pixel_ratio as f32, 0.0)),
        );
    }

    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frame_bind_group: &wgpu::BindGroup,
        tier: QualityTier,
        current: usize,
    ) {
        if self.count == 0 {
            return;
        }

        pass.set_pipeline(self.pipelines.for_tier(tier));
        pass.set_bind_group(0, frame_bind_group, &[]);
        pass.set_bind_group(1, &self.bind_groups[current], &[]);
        pass.draw(0..6, 0..self.count);
    }
}
