use glam::{DMat4, DVec4, Mat4, Vec4};

use crate::bench_bounds::BenchBounds;
use crate::bond_cylinders::BondCylinders;
use crate::cylinder_instance::CylinderInstance;
use crate::layout_entries::uniform_entry;
use crate::lighting_rig::LightingRig;
use crate::mesh_buffers::MeshBuffers;
use crate::shadow_caster_state::ShadowCasterState;
use crate::shadow_view::ShadowView;
use crate::sphere_impostors::SphereImpostors;
use crate::sphere_instance::SphereInstance;

pub(crate) struct ShadowMap {
    pub(crate) view: wgpu::TextureView,
    pub(crate) sampler: wgpu::Sampler,
    light: wgpu::Buffer,
    light_bind_group: wgpu::BindGroup,
    sphere_pipeline: wgpu::RenderPipeline,
    cylinder_pipeline: wgpu::RenderPipeline,
    drawn: Option<ShadowCasterState>,
}

impl ShadowMap {
    pub(crate) const BIAS: f32 = -0.0004;
    pub(crate) const NORMAL_BIAS: f32 = 0.02;
    pub(crate) const RADIUS_TEXELS: f32 = 3.0;
    const SIZE: u32 = 2048;
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
    const SMALLEST_EXTENT: f64 = 14.0;
    const EXTENT_PER_RADIUS: f64 = 1.4;
    const NEAR: f64 = 1.0;
    const FAR: f64 = 60.0;

    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("shadow map"),
                size: wgpu::Extent3d { width: Self::SIZE, height: Self::SIZE, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: Self::FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let light = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shadow light"),
            size: size_of::<ShadowView>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let light_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow light"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, false)],
        });
        let light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow light"),
            layout: &light_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: light.as_entire_binding() }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow casters"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shadow_casters.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow casters"),
            bind_group_layouts: &[Some(&light_layout)],
            immediate_size: 0,
        });
        let depth_stencil = wgpu::DepthStencilState {
            format: Self::FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        };
        let sphere_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sphere casters"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("sphere_vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<SphereInstance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4],
                })],
            },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: Some(depth_stencil.clone()),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("sphere_fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[],
            }),
            multiview_mask: None,
            cache: None,
        });
        let cylinder_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cylinder casters"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("cylinder_vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(MeshBuffers::VERTEX_LAYOUT), Some(CylinderInstance::LAYOUT)],
            },
            primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Front), ..Default::default() },
            depth_stencil: Some(depth_stencil),
            multisample: wgpu::MultisampleState::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });

        Self { view, sampler, light, light_bind_group, sphere_pipeline, cylinder_pipeline, drawn: None }
    }

    pub(crate) fn extent_for(bounds: &BenchBounds) -> f64 {
        Self::SMALLEST_EXTENT.max(bounds.bounding_radius() * Self::EXTENT_PER_RADIUS)
    }

    pub(crate) fn lookup_matrix(extent: f64) -> Mat4 {
        let depth_span = Self::FAR - Self::NEAR;
        let lookup = DMat4::from_cols(
            DVec4::new(0.5 / extent, 0.0, 0.0, 0.0),
            DVec4::new(0.0, 0.5 / extent, 0.0, 0.0),
            DVec4::new(0.0, 0.0, -1.0 / depth_span, 0.0),
            DVec4::new(0.5, 0.5, -Self::NEAR / depth_span, 1.0),
        );

        (lookup * LightingRig::key_view()).as_mat4()
    }

    pub(crate) fn update(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        casters: ShadowCasterState,
        spheres: &SphereImpostors,
        cylinders: &BondCylinders,
    ) {
        if self.drawn == Some(casters) {
            return;
        }

        let depth_span = Self::FAR - Self::NEAR;
        let shadow_view = ShadowView {
            view: LightingRig::key_view().as_mat4(),
            projection: DMat4::from_cols(
                DVec4::new(1.0 / casters.extent, 0.0, 0.0, 0.0),
                DVec4::new(0.0, 1.0 / casters.extent, 0.0, 0.0),
                DVec4::new(0.0, 0.0, -1.0 / depth_span, 0.0),
                DVec4::new(0.0, 0.0, -Self::NEAR / depth_span, 1.0),
            )
            .as_mat4(),
            depth_range: Vec4::new(Self::NEAR as f32, Self::FAR as f32, 0.0, 0.0),
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("shadow map") });

        queue.write_buffer(&self.light, 0, bytemuck::bytes_of(&shadow_view));

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow map"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            pass.set_bind_group(0, &self.light_bind_group, &[]);
            pass.set_pipeline(&self.sphere_pipeline);
            spheres.draw_instances(&mut pass);
            pass.set_pipeline(&self.cylinder_pipeline);
            cylinders.draw_instances(&mut pass, casters.detail);
        }

        queue.submit([encoder.finish()]);
        self.drawn = Some(casters);
    }
}
