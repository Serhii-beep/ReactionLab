use glam::Vec4;
use wgpu::util::DeviceExt;

use crate::fullscreen_pass::{cleared, draw_fullscreen, fullscreen_pipeline};
use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::render_target::{RenderTarget, render_target};

struct SmaaTargets {
    edges: RenderTarget,
    weights: RenderTarget,
    edges_bind_group: wgpu::BindGroup,
    weights_bind_group: wgpu::BindGroup,
    blend_bind_group: wgpu::BindGroup,
}

pub(crate) struct Smaa {
    edges: wgpu::RenderPipeline,
    weights: wgpu::RenderPipeline,
    blend: wgpu::RenderPipeline,
    edges_layout: wgpu::BindGroupLayout,
    weights_layout: wgpu::BindGroupLayout,
    blend_layout: wgpu::BindGroupLayout,
    area: wgpu::TextureView,
    search: wgpu::TextureView,
    linear_sampler: wgpu::Sampler,
    nearest_sampler: wgpu::Sampler,
    targets: Option<SmaaTargets>,
}

impl Smaa {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const OUTPUT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

    pub(crate) fn new(
        device: &wgpu::Device,
        area: &wgpu::TextureView,
        search: &wgpu::TextureView,
        linear_sampler: &wgpu::Sampler,
        nearest_sampler: &wgpu::Sampler,
    ) -> Self {
        let filterable = wgpu::TextureSampleType::Float { filterable: true };
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let filtering = wgpu::SamplerBindingType::Filtering;
        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries })
        };
        let edges_layout = layout(
            "smaa edges",
            &[uniform_entry(0, fragment, false), texture_entry(1, filterable), sampler_entry(2, filtering)],
        );
        let weights_layout = layout(
            "smaa weights",
            &[
                uniform_entry(0, fragment, false),
                texture_entry(1, filterable),
                texture_entry(2, filterable),
                texture_entry(3, filterable),
                sampler_entry(4, filtering),
                sampler_entry(5, wgpu::SamplerBindingType::NonFiltering),
            ],
        );
        let blend_layout = layout(
            "smaa blend",
            &[
                uniform_entry(0, fragment, false),
                texture_entry(1, filterable),
                texture_entry(2, filterable),
                sampler_entry(3, filtering),
            ],
        );
        let shader = |label, source: &str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(
                    [include_str!("shaders/fullscreen.wgsl"), include_str!("shaders/webgl_space.wgsl"), source]
                        .concat()
                        .into(),
                ),
            })
        };
        let edges_shader = shader("smaa edges", include_str!("shaders/smaa_edges.wgsl"));
        let weights_shader = shader("smaa weights", include_str!("shaders/smaa_weights.wgsl"));
        let blend_shader = shader("smaa blend", include_str!("shaders/smaa_blend.wgsl"));
        let target = [Some(Self::FORMAT.into())];
        let output_target = [Some(Self::OUTPUT_FORMAT.into())];

        Self {
            edges: fullscreen_pipeline(device, &edges_shader, "fragment_main", &edges_layout, &target, &[]),
            weights: fullscreen_pipeline(device, &weights_shader, "fragment_main", &weights_layout, &target, &[]),
            blend: fullscreen_pipeline(device, &blend_shader, "fragment_main", &blend_layout, &output_target, &[]),
            edges_layout,
            weights_layout,
            blend_layout,
            area: area.clone(),
            search: search.clone(),
            linear_sampler: linear_sampler.clone(),
            nearest_sampler: nearest_sampler.clone(),
            targets: None,
        }
    }

    pub(crate) fn fit(&mut self, device: &wgpu::Device, scene: &wgpu::TextureView, width: u32, height: u32) {
        let edges = render_target(device, "smaa edges", width, height, Self::FORMAT, 1);
        let weights = render_target(device, "smaa weights", width, height, Self::FORMAT, 1);
        let settings = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("smaa settings"),
            contents: bytemuck::bytes_of(&Vec4::new(width as f32, height as f32, 0.0, 0.0)),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = |layout: &wgpu::BindGroupLayout, resources: &[wgpu::BindingResource<'_>]| {
            let entries: Vec<_> = resources
                .iter()
                .enumerate()
                .map(|(binding, resource)| wgpu::BindGroupEntry { binding: binding as u32, resource: resource.clone() })
                .collect();

            device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("smaa"), layout, entries: &entries })
        };
        let edges_bind_group = bind_group(
            &self.edges_layout,
            &[
                settings.as_entire_binding(),
                wgpu::BindingResource::TextureView(scene),
                wgpu::BindingResource::Sampler(&self.linear_sampler),
            ],
        );
        let weights_bind_group = bind_group(
            &self.weights_layout,
            &[
                settings.as_entire_binding(),
                wgpu::BindingResource::TextureView(&edges),
                wgpu::BindingResource::TextureView(&self.area),
                wgpu::BindingResource::TextureView(&self.search),
                wgpu::BindingResource::Sampler(&self.linear_sampler),
                wgpu::BindingResource::Sampler(&self.nearest_sampler),
            ],
        );
        let blend_bind_group = bind_group(
            &self.blend_layout,
            &[
                settings.as_entire_binding(),
                wgpu::BindingResource::TextureView(scene),
                wgpu::BindingResource::TextureView(&weights),
                wgpu::BindingResource::Sampler(&self.linear_sampler),
            ],
        );

        self.targets = Some(SmaaTargets { edges, weights, edges_bind_group, weights_bind_group, blend_bind_group });
    }

    pub(crate) fn release(&mut self) {
        self.targets = None;
    }

    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, smoothed: &wgpu::TextureView) {
        let Some(targets) = &self.targets else {
            return;
        };
        let opaque_black = wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };

        draw_fullscreen(
            encoder,
            "smaa edges",
            &[cleared(&targets.edges, opaque_black)],
            &self.edges,
            &targets.edges_bind_group,
            None,
        );
        draw_fullscreen(
            encoder,
            "smaa weights",
            &[cleared(&targets.weights, wgpu::Color::TRANSPARENT)],
            &self.weights,
            &targets.weights_bind_group,
            None,
        );
        draw_fullscreen(
            encoder,
            "smaa blend",
            &[cleared(smoothed, wgpu::Color::TRANSPARENT)],
            &self.blend,
            &targets.blend_bind_group,
            None,
        );
    }
}
