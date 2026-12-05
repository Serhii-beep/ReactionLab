use glam::Vec4;
use wgpu::Color;

use crate::hull_instance::HullInstance;
use crate::instance_buffer::InstanceBuffer;
use crate::layout_entries::uniform_entry;
use crate::mesh_buffers::MeshBuffers;
use crate::mesh_geometry::MeshGeometry;
use crate::scene_pipeline::ScenePipeline;
use crate::selection_outline::SelectionOutline;
use crate::shader_preludes::FLAT_SHADER_PRELUDE;
use crate::tier_pipelines::TierPipelines;
use crate::{LevelOfDetail, QualityTier};

pub(crate) struct OutlineHulls {
    sphere_pipelines: TierPipelines,
    cylinder_pipelines: TierPipelines,
    accent: wgpu::Buffer,
    accent_bind_group: wgpu::BindGroup,
    cylinder_mesh: MeshBuffers,
    spheres: InstanceBuffer,
    cylinders: InstanceBuffer,
}

impl OutlineHulls {
    const SPHERE_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Vec4>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &wgpu::vertex_attr_array![0 => Float32x4],
    };

    pub(crate) fn new(device: &wgpu::Device, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let shader = |label, sources: &[&str]| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl([&[FLAT_SHADER_PRELUDE], sources].concat().concat().into()),
            })
        };
        let sphere_shader = shader(
            "sphere hulls",
            &[
                include_str!("shaders/impostor.wgsl"),
                include_str!("shaders/outline.wgsl"),
                include_str!("shaders/outline_sphere.wgsl"),
            ],
        );
        let cylinder_shader = shader(
            "cylinder hulls",
            &[include_str!("shaders/outline.wgsl"), include_str!("shaders/outline_cylinder.wgsl")],
        );
        let accent = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("outline accent"),
            size: size_of::<Vec4>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let accent_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("outline accent"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::FRAGMENT, false)],
        });
        let accent_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("outline accent"),
            layout: &accent_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: accent.as_entire_binding() }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("selection outline"),
            bind_group_layouts: &[Some(frame_layout), Some(&accent_layout)],
            immediate_size: 0,
        });
        let sphere_pipeline = ScenePipeline {
            label: "sphere hulls",
            layout: &layout,
            shader: &sphere_shader,
            buffers: &[Some(Self::SPHERE_LAYOUT)],
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_write: true,
            blend: None,
        };
        let cylinder_pipeline = ScenePipeline {
            label: "cylinder hulls",
            layout: &layout,
            shader: &cylinder_shader,
            buffers: &[Some(MeshBuffers::VERTEX_LAYOUT), Some(HullInstance::LAYOUT)],
            primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Front), ..Default::default() },
            depth_write: true,
            blend: None,
        };
        let cylinder = MeshGeometry::cylinder(LevelOfDetail::Low.cylinder_segments(), true);

        Self {
            sphere_pipelines: TierPipelines::new(|tier| sphere_pipeline.create(device, tier)),
            cylinder_pipelines: TierPipelines::new(|tier| cylinder_pipeline.create(device, tier)),
            accent,
            accent_bind_group,
            cylinder_mesh: MeshBuffers::new(device, "cylinder hull", &cylinder),
            spheres: InstanceBuffer::new(device, "sphere hulls"),
            cylinders: InstanceBuffer::new(device, "cylinder hulls"),
        }
    }

    pub(crate) fn write(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        outline: &SelectionOutline,
        accent: Color,
    ) {
        let linear = Vec4::new(accent.r as f32, accent.g as f32, accent.b as f32, 1.0);

        queue.write_buffer(&self.accent, 0, bytemuck::bytes_of(&linear));
        self.spheres.write(device, queue, &outline.sphere_hulls);
        self.cylinders.write(device, queue, &outline.cylinder_hulls);
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, frame_bind_group: &wgpu::BindGroup, tier: QualityTier) {
        if self.spheres.count() > 0 {
            pass.set_pipeline(self.sphere_pipelines.for_tier(tier));
            pass.set_bind_group(0, frame_bind_group, &[]);
            pass.set_bind_group(1, &self.accent_bind_group, &[]);
            pass.set_vertex_buffer(0, self.spheres.buffer().slice(..));
            pass.draw(0..4, 0..self.spheres.count());
        }

        if self.cylinders.count() > 0 {
            pass.set_pipeline(self.cylinder_pipelines.for_tier(tier));
            pass.set_bind_group(0, frame_bind_group, &[]);
            pass.set_bind_group(1, &self.accent_bind_group, &[]);
            pass.set_vertex_buffer(1, self.cylinders.buffer().slice(..));
            self.cylinder_mesh.draw(pass, 0..self.cylinders.count());
        }
    }
}
