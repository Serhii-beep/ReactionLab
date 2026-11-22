use crate::bench_frame::BenchFrame;
use crate::dfg_texture::DfgTexture;
use crate::environment_map::EnvironmentMap;
use crate::frame_targets::FrameTargets;
use crate::ground::Ground;
use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::output_pass::OutputPass;
use crate::{BenchCamera, FrameOutcome, GpuContext, Look, SceneSurface};

pub struct BenchRenderer {
    targets: FrameTargets,
    frame: wgpu::Buffer,
    frame_bind_group: wgpu::BindGroup,
    ground: Ground,
    output_pass: OutputPass,
}

impl BenchRenderer {
    pub fn new(gpu: &GpuContext, width: u32, height: u32, output_format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let targets = FrameTargets::new(device, width, height);
        let linear_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let dfg = DfgTexture::new(device, &gpu.queue);
        let environment = EnvironmentMap::room(device, &gpu.queue, &dfg.view, &linear_sampler);
        let frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("bench frame"),
            size: size_of::<BenchFrame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bench frame"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, false),
                texture_entry(1, wgpu::TextureSampleType::Float { filterable: true }),
                sampler_entry(2),
                texture_entry(3, wgpu::TextureSampleType::Float { filterable: true }),
            ],
        });
        let frame_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bench frame"),
            layout: &frame_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: frame.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&environment.atlas) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&linear_sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&dfg.view) },
            ],
        });
        let ground = Ground::new(device, &frame_layout);
        let output_pass = OutputPass::new(device, output_format, &targets.scene_resolve);

        Self { targets, frame, frame_bind_group, ground, output_pass }
    }

    pub fn resize(&mut self, gpu: &GpuContext, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        self.targets = FrameTargets::new(&gpu.device, width, height);
        self.output_pass.bind_scene(&gpu.device, &self.targets.scene_resolve);
    }

    pub fn draw(
        &self,
        gpu: &GpuContext,
        surface: &SceneSurface,
        look: &Look,
        camera: &BenchCamera,
        before_present: impl FnOnce(),
    ) -> FrameOutcome {
        surface.present(gpu, |encoder, view| self.record(gpu, encoder, view, look, camera), before_present)
    }

    fn record(
        &self,
        gpu: &GpuContext,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        look: &Look,
        camera: &BenchCamera,
    ) {
        let frame = BenchFrame::new(&camera.scene_camera(), look, camera.stage_scale());

        gpu.queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        self.ground.set_color(&gpu.queue, look.ground);
        self.output_pass.write_settings(&gpu.queue, look.exposure, look.background);

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bench"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.scene_color,
                    depth_slice: None,
                    resolve_target: Some(&self.targets.scene_resolve),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.targets.scene_depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });

            self.ground.draw(&mut pass, &self.frame_bind_group);
        }

        self.output_pass.draw(encoder, output);
    }
}
