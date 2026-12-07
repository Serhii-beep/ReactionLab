use glam::Vec4;
use wgpu::util::DeviceExt;

use crate::fullscreen_pass::{cleared, draw_fullscreen, fullscreen_pipeline};
use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::render_target::{RenderTarget, render_target};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct BloomSettings {
    resolution: Vec4,
    threshold_smoothing: Vec4,
    intensity_radius: Vec4,
}

struct BloomStep {
    target: RenderTarget,
    bind_group: wgpu::BindGroup,
}

pub(crate) struct Bloom {
    luminance: wgpu::RenderPipeline,
    downsample: wgpu::RenderPipeline,
    upsample: wgpu::RenderPipeline,
    blend: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    linear_sampler: wgpu::Sampler,
    steps: Vec<(&'static str, BloomStep)>,
    blend_bind_group: Option<wgpu::BindGroup>,
}

impl Bloom {
    const THRESHOLD: f32 = 1.8 * 1.15;
    const SMOOTHING: f32 = 1.8;
    const INTENSITY: f32 = 0.5;
    const RADIUS: f32 = 0.85;
    const LEVELS: usize = 8;
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

    pub(crate) fn new(device: &wgpu::Device, linear_sampler: &wgpu::Sampler) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    include_str!("shaders/fullscreen.wgsl"),
                    include_str!("shaders/webgl_space.wgsl"),
                    include_str!("shaders/bloom.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let filterable = wgpu::TextureSampleType::Float { filterable: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bloom"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::FRAGMENT, false),
                texture_entry(1, filterable),
                texture_entry(2, filterable),
                sampler_entry(3, wgpu::SamplerBindingType::Filtering),
            ],
        });
        let target = [Some(Self::FORMAT.into())];
        let pipeline = |entry_point| fullscreen_pipeline(device, &shader, entry_point, &layout, &target, &[]);

        Self {
            luminance: pipeline("luminance_main"),
            downsample: pipeline("downsample_main"),
            upsample: pipeline("upsample_main"),
            blend: pipeline("blend_main"),
            layout,
            linear_sampler: linear_sampler.clone(),
            steps: Vec::new(),
            blend_bind_group: None,
        }
    }

    pub(crate) fn fit(&mut self, device: &wgpu::Device, scene: &wgpu::TextureView, width: u32, height: u32) {
        let luminance_target = render_target(device, "bloom luminance", width, height, Self::FORMAT, 1);
        let luminance = self.step(device, luminance_target, scene, scene, (width, height), (width, height));
        let mut sizes = Vec::with_capacity(Self::LEVELS);
        let (mut level_width, mut level_height) = (width, height);

        for _ in 0..Self::LEVELS {
            level_width = (f64::from(level_width) * 0.5).round() as u32;
            level_height = (f64::from(level_height) * 0.5).round() as u32;
            sizes.push((level_width, level_height));
        }

        let mut downsampled: Vec<BloomStep> = Vec::with_capacity(Self::LEVELS);

        for (level, &size) in sizes.iter().enumerate() {
            let (source, source_size) = match downsampled.last() {
                Some(previous) => (&previous.target, sizes[level - 1]),
                None => (&luminance.target, (width, height)),
            };
            let target = render_target(device, "bloom downsample", size.0, size.1, Self::FORMAT, 1);
            let step = self.step(device, target, source, source, size, source_size);

            downsampled.push(step);
        }

        let mut upsampled: Vec<(usize, BloomStep)> = Vec::with_capacity(Self::LEVELS - 1);

        for level in (0..Self::LEVELS - 1).rev() {
            let (source, source_size) = match upsampled.last() {
                Some((previous_level, previous)) => (&previous.target, sizes[*previous_level]),
                None => (&downsampled[Self::LEVELS - 1].target, sizes[Self::LEVELS - 1]),
            };
            let target = render_target(device, "bloom upsample", sizes[level].0, sizes[level].1, Self::FORMAT, 1);
            let step = self.step(device, target, source, &downsampled[level].target, sizes[level], source_size);

            upsampled.push((level, step));
        }

        let bloom_map = &upsampled.last().map(|(_, step)| step).unwrap_or(&downsampled[0]).target;

        self.blend_bind_group =
            Some(self.bind_group(device, bloom_map, scene, (width, height), (sizes[0].0, sizes[0].1)));
        self.steps = std::iter::once(("bloom luminance", luminance))
            .chain(downsampled.into_iter().map(|step| ("bloom downsample", step)))
            .chain(upsampled.into_iter().map(|(_, step)| ("bloom upsample", step)))
            .collect();
    }

    pub(crate) fn release(&mut self) {
        self.steps.clear();
        self.blend_bind_group = None;
    }

    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, bloomed: &wgpu::TextureView) {
        let Some(blend_bind_group) = &self.blend_bind_group else {
            return;
        };

        for (index, (label, step)) in self.steps.iter().enumerate() {
            let pipeline = match index {
                0 => &self.luminance,
                index if index <= Self::LEVELS => &self.downsample,
                _ => &self.upsample,
            };

            draw_fullscreen(
                encoder,
                label,
                &[cleared(&step.target, wgpu::Color::TRANSPARENT)],
                pipeline,
                &step.bind_group,
                None,
            );
        }

        draw_fullscreen(
            encoder,
            "bloom blend",
            &[cleared(bloomed, wgpu::Color::TRANSPARENT)],
            &self.blend,
            blend_bind_group,
            None,
        );
    }

    fn step(
        &self,
        device: &wgpu::Device,
        target: RenderTarget,
        source: &wgpu::TextureView,
        support: &wgpu::TextureView,
        size: (u32, u32),
        source_size: (u32, u32),
    ) -> BloomStep {
        let bind_group = self.bind_group(device, source, support, size, source_size);

        BloomStep { target, bind_group }
    }

    fn bind_group(
        &self,
        device: &wgpu::Device,
        source: &wgpu::TextureView,
        support: &wgpu::TextureView,
        size: (u32, u32),
        source_size: (u32, u32),
    ) -> wgpu::BindGroup {
        let settings = BloomSettings {
            resolution: Vec4::new(size.0 as f32, size.1 as f32, 1.0 / source_size.0 as f32, 1.0 / source_size.1 as f32),
            threshold_smoothing: Vec4::new(Self::THRESHOLD, Self::SMOOTHING, 0.0, 0.0),
            intensity_radius: Vec4::new(Self::INTENSITY, Self::RADIUS, 0.0, 0.0),
        };
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("bloom settings"),
            contents: bytemuck::bytes_of(&settings),
            usage: wgpu::BufferUsages::UNIFORM,
        });

        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bloom"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(source) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(support) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&self.linear_sampler) },
            ],
        })
    }
}
