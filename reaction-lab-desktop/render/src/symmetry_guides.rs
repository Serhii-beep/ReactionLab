use std::ops::Range;

use glam::{DMat4, DQuat, DVec3};

use crate::QualityTier;
use crate::SymmetryGuideSet;
use crate::guide_instance::GuideInstance;
use crate::mesh_buffers::MeshBuffers;
use crate::mesh_geometry::MeshGeometry;
use crate::scene_pipeline::ScenePipeline;
use crate::shader_preludes::FLAT_SHADER_PRELUDE;
use crate::three_math::turn_between_unit_vectors;
use crate::tier_pipelines::TierPipelines;

pub(crate) struct SymmetryGuides {
    opaque: TierPipelines,
    translucent: TierPipelines,
    rod: MeshBuffers,
    disc: MeshBuffers,
    marker: MeshBuffers,
    instances: wgpu::Buffer,
    capacity: u64,
    rods: Range<u32>,
    markers: Range<u32>,
    discs: Range<u32>,
    uploaded: Option<(u64, [f32; 4])>,
}

impl SymmetryGuides {
    const AXIS_REACH: f64 = 1.45;
    const AXIS_THICKNESS: f64 = 0.022;
    const PRINCIPAL_AXIS_THICKNESS: f64 = 0.036;
    const PLANE_REACH: f64 = 1.2;
    const PLANE_OPACITY: f32 = 0.14;
    const INVERSION_MARKER_RADIUS: f64 = 0.07;
    const ROD_SEGMENTS: u16 = 12;
    const DISC_SEGMENTS: u16 = 64;
    const MARKER_WIDTH_SEGMENTS: u16 = 16;
    const MARKER_HEIGHT_SEGMENTS: u16 = 12;
    const INITIAL_CAPACITY: u64 = 16;
    const UP: DVec3 = DVec3::Y;
    const FACING: DVec3 = DVec3::Z;

    pub(crate) fn new(device: &wgpu::Device, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("symmetry guides"),
            source: wgpu::ShaderSource::Wgsl(
                [FLAT_SHADER_PRELUDE, include_str!("shaders/symmetry_guide.wgsl")].concat().into(),
            ),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("symmetry guides"),
            bind_group_layouts: &[Some(frame_layout)],
            immediate_size: 0,
        });
        let buffers = [Some(MeshBuffers::VERTEX_LAYOUT), Some(GuideInstance::LAYOUT)];
        let opaque = ScenePipeline {
            label: "symmetry guides",
            layout: &layout,
            shader: &shader,
            buffers: &buffers,
            primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() },
            depth_write: true,
            blend: None,
        };
        let translucent = ScenePipeline {
            label: "symmetry planes",
            layout: &layout,
            shader: &shader,
            buffers: &buffers,
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_write: false,
            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
        };

        Self {
            opaque: TierPipelines::new(|tier| opaque.create(device, tier)),
            translucent: TierPipelines::new(|tier| translucent.create(device, tier)),
            rod: MeshBuffers::new(device, "symmetry rod", &MeshGeometry::cylinder(Self::ROD_SEGMENTS, false)),
            disc: MeshBuffers::new(device, "symmetry disc", &MeshGeometry::circle(Self::DISC_SEGMENTS)),
            marker: MeshBuffers::new(
                device,
                "symmetry marker",
                &MeshGeometry::sphere(Self::MARKER_WIDTH_SEGMENTS, Self::MARKER_HEIGHT_SEGMENTS),
            ),
            instances: Self::buffer_of(device, Self::INITIAL_CAPACITY),
            capacity: Self::INITIAL_CAPACITY,
            rods: 0..0,
            markers: 0..0,
            discs: 0..0,
            uploaded: None,
        }
    }

    pub(crate) fn write(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        guides: Option<&SymmetryGuideSet>,
        revision: u64,
        accent: wgpu::Color,
    ) {
        let color = [accent.r as f32, accent.g as f32, accent.b as f32, 1.0];

        if self.uploaded == Some((revision, color)) {
            return;
        }

        self.uploaded = Some((revision, color));

        let Some(guides) = guides else {
            self.rods = 0..0;
            self.markers = 0..0;
            self.discs = 0..0;

            return;
        };
        let principal_order = guides.axes.iter().map(|axis| axis.order).max().unwrap_or(0);
        let mut instances: Vec<GuideInstance> = guides
            .axes
            .iter()
            .map(|axis| {
                let thickness =
                    if axis.order == principal_order { Self::PRINCIPAL_AXIS_THICKNESS } else { Self::AXIS_THICKNESS };

                Self::instance(
                    guides.center,
                    Self::turn_onto(Self::UP, axis.direction),
                    DVec3::new(thickness, 2.0 * Self::AXIS_REACH * guides.radius, thickness),
                    color,
                )
            })
            .collect();
        let rods_end = instances.len() as u32;

        if guides.inversion_center {
            instances.push(Self::instance(
                guides.center,
                DQuat::IDENTITY,
                DVec3::splat(Self::INVERSION_MARKER_RADIUS),
                color,
            ));
        }

        let markers_end = instances.len() as u32;
        let plane_color = [color[0], color[1], color[2], Self::PLANE_OPACITY];

        instances.extend(guides.plane_normals.iter().map(|normal| {
            Self::instance(
                guides.center,
                Self::turn_onto(Self::FACING, *normal),
                DVec3::splat(Self::PLANE_REACH * guides.radius),
                plane_color,
            )
        }));

        let needed = instances.len() as u64;

        if needed > self.capacity {
            self.capacity = needed.next_power_of_two();
            self.instances = Self::buffer_of(device, self.capacity);
        }

        if !instances.is_empty() {
            queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&instances));
        }

        self.rods = 0..rods_end;
        self.markers = rods_end..markers_end;
        self.discs = markers_end..instances.len() as u32;
    }

    pub(crate) fn draw_opaque(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frame_bind_group: &wgpu::BindGroup,
        tier: QualityTier,
    ) {
        if self.rods.is_empty() && self.markers.is_empty() {
            return;
        }

        pass.set_pipeline(self.opaque.for_tier(tier));
        pass.set_bind_group(0, frame_bind_group, &[]);
        pass.set_vertex_buffer(1, self.instances.slice(..));
        self.rod.draw(pass, self.rods.clone());
        self.marker.draw(pass, self.markers.clone());
    }

    pub(crate) fn draw_translucent(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frame_bind_group: &wgpu::BindGroup,
        tier: QualityTier,
    ) {
        if self.discs.is_empty() {
            return;
        }

        pass.set_pipeline(self.translucent.for_tier(tier));
        pass.set_bind_group(0, frame_bind_group, &[]);
        pass.set_vertex_buffer(1, self.instances.slice(..));
        self.disc.draw(pass, self.discs.clone());
    }

    fn turn_onto(along: DVec3, direction: DVec3) -> DQuat {
        turn_between_unit_vectors(along, direction.normalize_or_zero())
    }

    fn instance(position: DVec3, rotation: DQuat, scale: DVec3, color: [f32; 4]) -> GuideInstance {
        GuideInstance {
            model: DMat4::from_scale_rotation_translation(scale, rotation, position).as_mat4().to_cols_array_2d(),
            color,
        }
    }

    fn buffer_of(device: &wgpu::Device, capacity: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("symmetry guides"),
            size: capacity * std::mem::size_of::<GuideInstance>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
}
