use glam::{Mat4, Vec4};
use wgpu::util::DeviceExt;

use crate::depth_of_field_settings::DepthOfFieldSettings;
use crate::focus_pass::FocusPass;
use crate::frame_targets::FrameTargets;
use crate::fullscreen_pass::{cleared, draw_fullscreen, fullscreen_pipeline};
use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::lens_focus::LensFocus;
use crate::render_target::render_target;

pub(crate) struct DepthOfField {
    pipelines: Vec<(&'static str, wgpu::RenderPipeline)>,
    layout: wgpu::BindGroupLayout,
    settings: wgpu::Buffer,
    linear_sampler: wgpu::Sampler,
    kernels: ([Vec4; 32], [Vec4; 8]),
    targets: Vec<wgpu::TextureView>,
    focused: Option<wgpu::Texture>,
    passes: Vec<FocusPass>,
    sizes: Vec4,
}

impl DepthOfField {
    const RESOLUTION_SCALE: f64 = 0.75;
    const COC_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const KAWASE_KERNELS: [f32; 4] = [0.0, 1.0, 1.0, 2.0];
    const COC: usize = 0;
    const KAWASE_A: usize = 1;
    const KAWASE_B: usize = 2;
    const COC_BLURRED: usize = 3;
    const MASKED: usize = 4;
    const INTERMEDIATE: usize = 5;
    const FAR: usize = 6;
    const NEAR: usize = 7;
    const FOCUSED: usize = 8;

    pub(crate) fn new(device: &wgpu::Device, linear_sampler: &wgpu::Sampler) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("depth of field"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    include_str!("shaders/fullscreen.wgsl"),
                    include_str!("shaders/webgl_space.wgsl"),
                    include_str!("shaders/depth_of_field.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let filterable = wgpu::TextureSampleType::Float { filterable: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("depth of field"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::FRAGMENT, false),
                texture_entry(1, filterable),
                texture_entry(2, filterable),
                texture_entry(3, filterable),
                texture_entry(4, filterable),
                texture_entry(5, filterable),
                sampler_entry(6, wgpu::SamplerBindingType::Filtering),
                texture_entry(7, wgpu::TextureSampleType::Float { filterable: false }),
                uniform_entry(8, wgpu::ShaderStages::FRAGMENT, false),
            ],
        });
        let coc_target = [Some(Self::COC_FORMAT.into())];
        let color_target = [Some(FrameTargets::HDR_FORMAT.into())];
        let pipeline = |entry_point, targets: &[Option<wgpu::ColorTargetState>], constants: &[(&str, f64)]| {
            fullscreen_pipeline(device, &shader, entry_point, &layout, targets, constants)
        };
        let pipelines = vec![
            ("coc", pipeline("coc_main", &coc_target, &[])),
            ("kawase", pipeline("kawase_main", &coc_target, &[])),
            ("copy", pipeline("copy_main", &coc_target, &[])),
            ("mask", pipeline("mask_main", &color_target, &[])),
            ("far base", pipeline("bokeh_main", &color_target, &[("FOREGROUND", 0.0), ("FILL", 0.0)])),
            ("far fill", pipeline("bokeh_main", &color_target, &[("FOREGROUND", 0.0), ("FILL", 1.0)])),
            ("near base", pipeline("bokeh_main", &color_target, &[("FOREGROUND", 1.0), ("FILL", 0.0)])),
            ("near fill", pipeline("bokeh_main", &color_target, &[("FOREGROUND", 1.0), ("FILL", 1.0)])),
            ("composite", pipeline("composite_main", &color_target, &[])),
        ];
        let settings = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("depth of field settings"),
            size: size_of::<DepthOfFieldSettings>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipelines,
            layout,
            settings,
            linear_sampler: linear_sampler.clone(),
            kernels: DepthOfFieldSettings::kernels(),
            targets: Vec::new(),
            focused: None,
            passes: Vec::new(),
            sizes: Vec4::ZERO,
        }
    }

    pub(crate) fn fit(
        &mut self,
        device: &wgpu::Device,
        scene: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        let scaled = |size: u32| ((f64::from(size) * Self::RESOLUTION_SCALE).round() as u32).max(1);
        let (scaled_width, scaled_height) = (scaled(width), scaled(height));
        let full = |label| render_target(device, label, width, height, FrameTargets::HDR_FORMAT, 1);
        let small = |label| render_target(device, label, scaled_width, scaled_height, FrameTargets::HDR_FORMAT, 1);
        let focused = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("focused"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FrameTargets::HDR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });

        self.sizes = Vec4::new(width as f32, height as f32, scaled_width as f32, scaled_height as f32);
        self.targets = vec![
            render_target(device, "coc", width, height, Self::COC_FORMAT, 1),
            render_target(device, "kawase a", scaled_width, scaled_height, Self::COC_FORMAT, 1),
            render_target(device, "kawase b", scaled_width, scaled_height, Self::COC_FORMAT, 1),
            render_target(device, "coc blurred", scaled_width, scaled_height, Self::COC_FORMAT, 1),
            full("masked"),
            small("bokeh intermediate"),
            full("bokeh far"),
            small("bokeh near"),
            focused.create_view(&wgpu::TextureViewDescriptor::default()),
        ];
        self.focused = Some(focused);

        let mut passes = vec![self.pass(device, "coc", Self::COC, 0.0, [scene, scene, scene, scene, scene], depth)];
        let mut previous = Self::COC;

        for (step, kernel) in Self::KAWASE_KERNELS.iter().enumerate() {
            let target = if step % 2 == 0 { Self::KAWASE_A } else { Self::KAWASE_B };
            let input = self.view(previous);

            passes.push(self.pass(device, "kawase", target, *kernel, [input, scene, scene, scene, scene], depth));
            previous = target;
        }

        let last_kawase = self.view(previous);
        let coc = self.view(Self::COC);
        let coc_blurred = self.view(Self::COC_BLURRED);
        let masked = self.view(Self::MASKED);
        let intermediate = self.view(Self::INTERMEDIATE);
        let far = self.view(Self::FAR);
        let near = self.view(Self::NEAR);

        passes.push(self.pass(
            device,
            "copy",
            Self::COC_BLURRED,
            0.0,
            [last_kawase, scene, scene, scene, scene],
            depth,
        ));
        passes.push(self.pass(device, "mask", Self::MASKED, 0.0, [scene, coc, scene, scene, scene], depth));
        passes.push(self.pass(device, "far base", Self::INTERMEDIATE, 0.0, [masked, coc, scene, scene, scene], depth));
        passes.push(self.pass(device, "far fill", Self::FAR, 0.0, [intermediate, coc, scene, scene, scene], depth));
        passes.push(self.pass(
            device,
            "near base",
            Self::INTERMEDIATE,
            0.0,
            [scene, coc_blurred, scene, scene, scene],
            depth,
        ));
        passes.push(self.pass(
            device,
            "near fill",
            Self::NEAR,
            0.0,
            [intermediate, coc_blurred, scene, scene, scene],
            depth,
        ));
        passes.push(self.pass(device, "composite", Self::FOCUSED, 0.0, [scene, coc_blurred, near, far, coc], depth));
        self.passes = passes;
    }

    pub(crate) fn release(&mut self) {
        self.passes.clear();
        self.targets.clear();
        self.focused = None;
    }

    pub(crate) fn write_settings(&self, queue: &wgpu::Queue, inverse_projection: Mat4, focus: &LensFocus) {
        let settings = DepthOfFieldSettings {
            inverse_projection,
            sizes: self.sizes,
            texel: Vec4::new(1.0 / self.sizes.x, 1.0 / self.sizes.y, 0.5 / self.sizes.x, 0.5 / self.sizes.y),
            focus: Vec4::new(focus.focus_distance as f32, focus.focus_range as f32, focus.bokeh_scale as f32, 0.0),
            kernel64: self.kernels.0,
            kernel16: self.kernels.1,
        };

        queue.write_buffer(&self.settings, 0, bytemuck::bytes_of(&settings));
    }

    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, scene: &wgpu::Texture) {
        let Some(focused) = &self.focused else {
            return;
        };

        for pass in &self.passes {
            let Some((_, pipeline)) = self.pipelines.iter().find(|(name, _)| *name == pass.pipeline) else {
                continue;
            };

            draw_fullscreen(
                encoder,
                pass.pipeline,
                &[cleared(&self.targets[pass.target], wgpu::Color::TRANSPARENT)],
                pipeline,
                &pass.bind_group,
                None,
            );
        }

        encoder.copy_texture_to_texture(
            focused.as_image_copy(),
            scene.as_image_copy(),
            wgpu::Extent3d { width: self.sizes.x as u32, height: self.sizes.y as u32, depth_or_array_layers: 1 },
        );
    }

    fn view(&self, target: usize) -> &wgpu::TextureView {
        &self.targets[target]
    }

    fn pass(
        &self,
        device: &wgpu::Device,
        pipeline: &'static str,
        target: usize,
        kernel: f32,
        inputs: [&wgpu::TextureView; 5],
        depth: &wgpu::TextureView,
    ) -> FocusPass {
        let full = matches!(target, Self::COC | Self::MASKED | Self::FAR | Self::FOCUSED);
        let target_size = if full { (self.sizes.x, self.sizes.y) } else { (self.sizes.z, self.sizes.w) };
        let pass_settings = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(pipeline),
            contents: bytemuck::bytes_of(&Vec4::new(target_size.0, target_size.1, kernel, 0.0)),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        let texture =
            |binding, view| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(view) };
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(pipeline),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.settings.as_entire_binding() },
                texture(1, inputs[0]),
                texture(2, inputs[1]),
                texture(3, inputs[2]),
                texture(4, inputs[3]),
                texture(5, inputs[4]),
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Sampler(&self.linear_sampler) },
                texture(7, depth),
                wgpu::BindGroupEntry { binding: 8, resource: pass_settings.as_entire_binding() },
            ],
        });

        FocusPass { pipeline, target, bind_group }
    }
}
