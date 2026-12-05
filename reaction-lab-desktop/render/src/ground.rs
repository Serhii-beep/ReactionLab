use glam::Vec4;
use wgpu::util::DeviceExt;

use crate::QualityTier;
use crate::layout_entries::uniform_entry;
use crate::mesh_buffers::MeshBuffers;
use crate::scene_pipeline::ScenePipeline;
use crate::shader_preludes::LIT_SHADER_PRELUDE;
use crate::tier_pipelines::TierPipelines;

pub(crate) struct Ground {
    pipelines: TierPipelines,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    material: wgpu::Buffer,
    material_bind_group: wgpu::BindGroup,
}

impl Ground {
    const RADIUS: f32 = 40.0;
    const SEGMENTS: u32 = 128;
    const ROUGHNESS: f32 = 0.95;

    pub(crate) fn new(device: &wgpu::Device, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ground"),
            source: wgpu::ShaderSource::Wgsl([LIT_SHADER_PRELUDE, include_str!("shaders/ground.wgsl")].concat().into()),
        });
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ground material"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::FRAGMENT, false)],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ground"),
            bind_group_layouts: &[Some(frame_layout), Some(&material_layout)],
            immediate_size: 0,
        });
        let pipeline = ScenePipeline {
            label: "ground",
            layout: &pipeline_layout,
            shader: &shader,
            buffers: &[Some(MeshBuffers::VERTEX_LAYOUT)],
            primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() },
            depth_write: true,
            blend: None,
        };
        let (disc_vertices, disc_indices) = Self::disc();
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ground vertices"),
            contents: bytemuck::cast_slice(&disc_vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ground indices"),
            contents: bytemuck::cast_slice(&disc_indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let material = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ground material"),
            contents: bytemuck::cast_slice(&[Vec4::ONE, Vec4::new(Self::ROUGHNESS, 0.0, 0.0, 0.0)]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let material_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ground material"),
            layout: &material_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: material.as_entire_binding() }],
        });

        Self {
            pipelines: TierPipelines::new(|tier| pipeline.create(device, tier)),
            vertices,
            indices,
            index_count: disc_indices.len() as u32,
            material,
            material_bind_group,
        }
    }

    pub(crate) fn set_color(&self, queue: &wgpu::Queue, color: wgpu::Color) {
        let linear = Vec4::new(color.r as f32, color.g as f32, color.b as f32, 1.0);

        queue.write_buffer(&self.material, 0, bytemuck::bytes_of(&linear));
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, frame_bind_group: &wgpu::BindGroup, tier: QualityTier) {
        pass.set_pipeline(self.pipelines.for_tier(tier));
        pass.set_bind_group(0, frame_bind_group, &[]);
        pass.set_bind_group(1, &self.material_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..self.index_count, 0, 0..1);
    }

    fn disc() -> (Vec<[f32; 6]>, Vec<u16>) {
        let mut vertices = vec![[0.0, 0.0, 0.0, 0.0, 1.0, 0.0]];

        for segment in 0..=Self::SEGMENTS {
            let angle = f64::from(segment) / f64::from(Self::SEGMENTS) * std::f64::consts::TAU;
            let radius = f64::from(Self::RADIUS);

            vertices.push([(radius * angle.cos()) as f32, 0.0, (-radius * angle.sin()) as f32, 0.0, 1.0, 0.0]);
        }

        let indices = (1..=Self::SEGMENTS as u16).flat_map(|segment| [segment, segment + 1, 0]).collect();

        (vertices, indices)
    }
}
