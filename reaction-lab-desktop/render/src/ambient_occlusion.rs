use glam::{Mat4, Vec4};
use wgpu::util::DeviceExt;

use crate::fullscreen_pass::{cleared, draw_fullscreen, fullscreen_pipeline};
use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::occlusion_kernels::{denoise_disk, hemisphere_samples};
use crate::render_target::render_target;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct OcclusionSettings {
    projection: Mat4,
    projection_inverse: Mat4,
    resolution: Vec4,
    radius_falloff: Vec4,
    near_far: Vec4,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct DenoiseSettings {
    projection_inverse: Mat4,
    resolution: Vec4,
    radii_falloff: Vec4,
    pass_index: Vec4,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CompositeSettings {
    projection_inverse: Mat4,
    resolution: Vec4,
    color: Vec4,
    intensity_falloff: Vec4,
    fog_near_far: Vec4,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct DownsampleSettings {
    projection_inverse: Mat4,
    resolution: Vec4,
}

pub(crate) struct OcclusionView {
    pub(crate) projection: Mat4,
    pub(crate) projection_inverse: Mat4,
    pub(crate) color: Vec4,
    pub(crate) fog_near: f32,
    pub(crate) fog_far: f32,
}

struct OcclusionTargets {
    width: u32,
    height: u32,
    half_resolution: bool,
    occlusion: wgpu::BindGroup,
    first_denoise: wgpu::BindGroup,
    second_denoise: wgpu::BindGroup,
    accumulation: wgpu::BindGroup,
    composite: wgpu::BindGroup,
    downsample: Option<wgpu::BindGroup>,
    written: wgpu::TextureView,
    read: wgpu::TextureView,
    accumulated: wgpu::TextureView,
    half_depth: wgpu::TextureView,
    half_normal: wgpu::TextureView,
}

pub(crate) struct AmbientOcclusion {
    full_occlusion: wgpu::RenderPipeline,
    half_occlusion: wgpu::RenderPipeline,
    denoise: wgpu::RenderPipeline,
    accumulation: wgpu::RenderPipeline,
    full_composite: wgpu::RenderPipeline,
    half_composite: wgpu::RenderPipeline,
    downsample: wgpu::RenderPipeline,
    occlusion_layout: wgpu::BindGroupLayout,
    denoise_layout: wgpu::BindGroupLayout,
    accumulation_layout: wgpu::BindGroupLayout,
    composite_layout: wgpu::BindGroupLayout,
    downsample_layout: wgpu::BindGroupLayout,
    occlusion_settings: wgpu::Buffer,
    first_denoise_settings: wgpu::Buffer,
    second_denoise_settings: wgpu::Buffer,
    composite_settings: wgpu::Buffer,
    downsample_settings: wgpu::Buffer,
    full_samples: wgpu::Buffer,
    half_samples: wgpu::Buffer,
    disk: wgpu::Buffer,
    blue_noise: wgpu::TextureView,
    linear_sampler: wgpu::Sampler,
    nearest_sampler: wgpu::Sampler,
    targets: Option<OcclusionTargets>,
}

impl AmbientOcclusion {
    const RADIUS: f32 = 0.9;
    const DISTANCE_FALLOFF: f32 = 0.6;
    const INTENSITY: f32 = 2.2;
    const NEAR: f32 = 0.1;
    const FAR: f32 = 200.0;
    const FULL_SAMPLES: usize = 64;
    const HALF_SAMPLES: usize = 16;
    const DENOISE_SAMPLES: usize = 8;
    const FULL_DENOISE_RADIUS: f32 = 6.0;
    const HALF_DENOISE_RADIUS: f32 = 12.0;
    const DENOISE_RINGS: f64 = 11.0;
    const OCCLUSION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    const ACCUMULATED_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
    const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

    pub(crate) fn new(
        device: &wgpu::Device,
        blue_noise: &wgpu::TextureView,
        linear_sampler: &wgpu::Sampler,
        nearest_sampler: &wgpu::Sampler,
    ) -> Self {
        let filterable = wgpu::TextureSampleType::Float { filterable: true };
        let unfilterable = wgpu::TextureSampleType::Float { filterable: false };
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let filtering = wgpu::SamplerBindingType::Filtering;
        let non_filtering = wgpu::SamplerBindingType::NonFiltering;
        let occlusion_layout = Self::layout(
            device,
            "occlusion",
            &[
                uniform_entry(0, fragment, false),
                uniform_entry(1, fragment, false),
                texture_entry(2, unfilterable),
                texture_entry(3, unfilterable),
                texture_entry(4, filterable),
                sampler_entry(5, non_filtering),
            ],
        );
        let denoise_layout = Self::layout(
            device,
            "occlusion denoise",
            &[
                uniform_entry(0, fragment, false),
                uniform_entry(1, fragment, false),
                texture_entry(2, filterable),
                texture_entry(3, unfilterable),
                texture_entry(4, filterable),
                sampler_entry(5, filtering),
                sampler_entry(6, non_filtering),
            ],
        );
        let accumulation_layout = Self::layout(device, "occlusion accumulation", &[texture_entry(0, filterable)]);
        let composite_layout = Self::layout(
            device,
            "occlusion composite",
            &[
                uniform_entry(0, fragment, false),
                texture_entry(1, filterable),
                texture_entry(2, unfilterable),
                texture_entry(3, filterable),
                texture_entry(4, unfilterable),
                sampler_entry(5, filtering),
                sampler_entry(6, non_filtering),
            ],
        );
        let downsample_layout = Self::layout(
            device,
            "depth downsample",
            &[uniform_entry(0, fragment, false), texture_entry(1, unfilterable), sampler_entry(2, non_filtering)],
        );
        let occlusion_shader = Self::shader(device, "occlusion", include_str!("shaders/occlusion.wgsl"));
        let denoise_shader = Self::shader(device, "occlusion denoise", include_str!("shaders/occlusion_denoise.wgsl"));
        let accumulation_shader =
            Self::shader(device, "occlusion accumulation", include_str!("shaders/occlusion_accumulation.wgsl"));
        let composite_shader =
            Self::shader(device, "occlusion composite", include_str!("shaders/occlusion_composite.wgsl"));
        let downsample_shader = Self::shader(device, "depth downsample", include_str!("shaders/depth_downsample.wgsl"));
        let occlusion_target = [Some(Self::OCCLUSION_FORMAT.into())];
        let accumulated_target = [Some(Self::ACCUMULATED_FORMAT.into())];
        let downsample_targets = [Some(Self::DEPTH_FORMAT.into()), Some(Self::ACCUMULATED_FORMAT.into())];
        let pipeline = |shader, layout, targets: &[Option<wgpu::ColorTargetState>], constants: &[(&str, f64)]| {
            fullscreen_pipeline(device, shader, "fragment_main", layout, targets, constants)
        };
        let full_samples = Self::FULL_SAMPLES as f64;
        let half_samples = Self::HALF_SAMPLES as f64;
        let denoise_samples = Self::DENOISE_SAMPLES as f64;

        Self {
            full_occlusion: pipeline(
                &occlusion_shader,
                &occlusion_layout,
                &occlusion_target,
                &[("SAMPLE_COUNT", full_samples), ("HALF_RESOLUTION", 0.0)],
            ),
            half_occlusion: pipeline(
                &occlusion_shader,
                &occlusion_layout,
                &occlusion_target,
                &[("SAMPLE_COUNT", half_samples), ("HALF_RESOLUTION", 1.0)],
            ),
            denoise: pipeline(
                &denoise_shader,
                &denoise_layout,
                &occlusion_target,
                &[("SAMPLE_COUNT", denoise_samples)],
            ),
            accumulation: pipeline(&accumulation_shader, &accumulation_layout, &accumulated_target, &[]),
            full_composite: pipeline(
                &composite_shader,
                &composite_layout,
                &accumulated_target,
                &[("HALF_RESOLUTION", 0.0)],
            ),
            half_composite: pipeline(
                &composite_shader,
                &composite_layout,
                &accumulated_target,
                &[("HALF_RESOLUTION", 1.0)],
            ),
            downsample: pipeline(&downsample_shader, &downsample_layout, &downsample_targets, &[]),
            occlusion_settings: Self::settings_buffer::<OcclusionSettings>(device, "occlusion settings"),
            first_denoise_settings: Self::settings_buffer::<DenoiseSettings>(device, "first denoise settings"),
            second_denoise_settings: Self::settings_buffer::<DenoiseSettings>(device, "second denoise settings"),
            composite_settings: Self::settings_buffer::<CompositeSettings>(device, "composite settings"),
            downsample_settings: Self::settings_buffer::<DownsampleSettings>(device, "downsample settings"),
            full_samples: Self::kernel_buffer(device, "full samples", &hemisphere_samples(Self::FULL_SAMPLES), 64),
            half_samples: Self::kernel_buffer(device, "half samples", &hemisphere_samples(Self::HALF_SAMPLES), 64),
            disk: Self::kernel_buffer(
                device,
                "denoise disk",
                &denoise_disk(Self::DENOISE_SAMPLES, Self::DENOISE_RINGS),
                16,
            ),
            occlusion_layout,
            denoise_layout,
            accumulation_layout,
            composite_layout,
            downsample_layout,
            blue_noise: blue_noise.clone(),
            linear_sampler: linear_sampler.clone(),
            nearest_sampler: nearest_sampler.clone(),
            targets: None,
        }
    }

    pub(crate) fn fit(
        &mut self,
        device: &wgpu::Device,
        scene_color: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
        half_resolution: bool,
    ) {
        let (internal_width, internal_height) = if half_resolution { (width / 2, height / 2) } else { (width, height) };
        let target = |label, format| render_target(device, label, internal_width, internal_height, format, 1);
        let written = target("occlusion written", Self::OCCLUSION_FORMAT);
        let read = target("occlusion read", Self::OCCLUSION_FORMAT);
        let accumulated = target("occlusion accumulated", Self::ACCUMULATED_FORMAT);
        let (half_width, half_height) = if half_resolution { (internal_width, internal_height) } else { (1, 1) };
        let half_depth = render_target(device, "half depth", half_width, half_height, Self::DEPTH_FORMAT, 1);
        let half_normal = render_target(device, "half normal", half_width, half_height, Self::ACCUMULATED_FORMAT, 1);
        let occlusion_depth = if half_resolution { &half_depth } else { depth };
        let occlusion_normal = if half_resolution { &half_normal } else { depth };
        let samples = if half_resolution { &self.half_samples } else { &self.full_samples };
        let occlusion = self.bind_group(
            device,
            &self.occlusion_layout,
            &[
                self.occlusion_settings.as_entire_binding(),
                samples.as_entire_binding(),
                wgpu::BindingResource::TextureView(occlusion_depth),
                wgpu::BindingResource::TextureView(occlusion_normal),
                wgpu::BindingResource::TextureView(&self.blue_noise),
                wgpu::BindingResource::Sampler(&self.nearest_sampler),
            ],
        );
        let denoise = |settings: &wgpu::Buffer, source: &wgpu::TextureView| {
            self.bind_group(
                device,
                &self.denoise_layout,
                &[
                    settings.as_entire_binding(),
                    self.disk.as_entire_binding(),
                    wgpu::BindingResource::TextureView(source),
                    wgpu::BindingResource::TextureView(occlusion_depth),
                    wgpu::BindingResource::TextureView(&self.blue_noise),
                    wgpu::BindingResource::Sampler(&self.linear_sampler),
                    wgpu::BindingResource::Sampler(&self.nearest_sampler),
                ],
            )
        };
        let first_denoise = denoise(&self.first_denoise_settings, &written);
        let second_denoise = denoise(&self.second_denoise_settings, &read);
        let accumulation =
            self.bind_group(device, &self.accumulation_layout, &[wgpu::BindingResource::TextureView(&written)]);
        let composite = self.bind_group(
            device,
            &self.composite_layout,
            &[
                self.composite_settings.as_entire_binding(),
                wgpu::BindingResource::TextureView(scene_color),
                wgpu::BindingResource::TextureView(depth),
                wgpu::BindingResource::TextureView(&accumulated),
                wgpu::BindingResource::TextureView(if half_resolution { &half_depth } else { depth }),
                wgpu::BindingResource::Sampler(&self.linear_sampler),
                wgpu::BindingResource::Sampler(&self.nearest_sampler),
            ],
        );
        let downsample = half_resolution.then(|| {
            self.bind_group(
                device,
                &self.downsample_layout,
                &[
                    self.downsample_settings.as_entire_binding(),
                    wgpu::BindingResource::TextureView(depth),
                    wgpu::BindingResource::Sampler(&self.nearest_sampler),
                ],
            )
        });

        self.targets = Some(OcclusionTargets {
            width,
            height,
            half_resolution,
            occlusion,
            first_denoise,
            second_denoise,
            accumulation,
            composite,
            downsample,
            written,
            read,
            accumulated,
            half_depth,
            half_normal,
        });
    }

    pub(crate) fn release(&mut self) {
        self.targets = None;
    }

    pub(crate) fn write_settings(&self, queue: &wgpu::Queue, view: &OcclusionView) {
        let Some(targets) = &self.targets else {
            return;
        };
        let full = Vec4::new(targets.width as f32, targets.height as f32, 0.0, 0.0);
        let internal = if targets.half_resolution {
            Vec4::new((targets.width / 2) as f32, (targets.height / 2) as f32, 0.0, 0.0)
        } else {
            full
        };
        let denoise_radius =
            if targets.half_resolution { Self::HALF_DENOISE_RADIUS * 0.5 } else { Self::FULL_DENOISE_RADIUS };
        let denoise = |pass_index: f32| DenoiseSettings {
            projection_inverse: view.projection_inverse,
            resolution: internal,
            radii_falloff: Vec4::new(denoise_radius, Self::RADIUS, Self::DISTANCE_FALLOFF, 0.0),
            pass_index: Vec4::new(pass_index, 0.0, 0.0, 0.0),
        };

        queue.write_buffer(
            &self.occlusion_settings,
            0,
            bytemuck::bytes_of(&OcclusionSettings {
                projection: view.projection,
                projection_inverse: view.projection_inverse,
                resolution: internal,
                radius_falloff: Vec4::new(Self::RADIUS, Self::DISTANCE_FALLOFF, 0.0, 0.0),
                near_far: Vec4::new(Self::NEAR, Self::FAR, 0.0, 0.0),
            }),
        );
        queue.write_buffer(&self.first_denoise_settings, 0, bytemuck::bytes_of(&denoise(0.0)));
        queue.write_buffer(&self.second_denoise_settings, 0, bytemuck::bytes_of(&denoise(1.0)));
        queue.write_buffer(
            &self.composite_settings,
            0,
            bytemuck::bytes_of(&CompositeSettings {
                projection_inverse: view.projection_inverse,
                resolution: full,
                color: view.color,
                intensity_falloff: Vec4::new(Self::INTENSITY, Self::DISTANCE_FALLOFF, 0.0, 0.0),
                fog_near_far: Vec4::new(view.fog_near, view.fog_far, 0.0, 0.0),
            }),
        );
        queue.write_buffer(
            &self.downsample_settings,
            0,
            bytemuck::bytes_of(&DownsampleSettings {
                projection_inverse: view.projection_inverse,
                resolution: Vec4::new(full.x, full.y, internal.x, internal.y),
            }),
        );
    }

    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, occluded: &wgpu::TextureView) {
        let Some(targets) = &self.targets else {
            return;
        };
        let transparent = wgpu::Color::TRANSPARENT;

        if let Some(downsample) = &targets.downsample {
            draw_fullscreen(
                encoder,
                "depth downsample",
                &[cleared(&targets.half_depth, transparent), cleared(&targets.half_normal, transparent)],
                &self.downsample,
                downsample,
                None,
            );
        }

        let occlusion = if targets.half_resolution { &self.half_occlusion } else { &self.full_occlusion };
        let composite = if targets.half_resolution { &self.half_composite } else { &self.full_composite };

        draw_fullscreen(
            encoder,
            "occlusion",
            &[cleared(&targets.written, transparent)],
            occlusion,
            &targets.occlusion,
            None,
        );
        draw_fullscreen(
            encoder,
            "first denoise",
            &[cleared(&targets.read, transparent)],
            &self.denoise,
            &targets.first_denoise,
            None,
        );
        draw_fullscreen(
            encoder,
            "second denoise",
            &[cleared(&targets.written, transparent)],
            &self.denoise,
            &targets.second_denoise,
            None,
        );
        draw_fullscreen(
            encoder,
            "occlusion accumulation",
            &[cleared(&targets.accumulated, transparent)],
            &self.accumulation,
            &targets.accumulation,
            None,
        );
        draw_fullscreen(
            encoder,
            "occlusion composite",
            &[cleared(occluded, transparent)],
            composite,
            &targets.composite,
            None,
        );
    }

    fn layout(device: &wgpu::Device, label: &str, entries: &[wgpu::BindGroupLayoutEntry]) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries })
    }

    fn shader(device: &wgpu::Device, label: &str, source: &str) -> wgpu::ShaderModule {
        let source = [
            include_str!("shaders/fullscreen.wgsl"),
            include_str!("shaders/webgl_space.wgsl"),
            include_str!("shaders/view_position.wgsl"),
            source,
        ]
        .concat();

        device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        })
    }

    fn settings_buffer<Settings>(device: &wgpu::Device, label: &str) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: size_of::<Settings>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn kernel_buffer(device: &wgpu::Device, label: &str, points: &[Vec4], capacity: usize) -> wgpu::Buffer {
        let mut contents = vec![Vec4::ZERO; capacity];

        contents[..points.len()].copy_from_slice(points);

        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::cast_slice(&contents),
            usage: wgpu::BufferUsages::UNIFORM,
        })
    }

    fn bind_group(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        resources: &[wgpu::BindingResource<'_>],
    ) -> wgpu::BindGroup {
        let entries: Vec<_> = resources
            .iter()
            .enumerate()
            .map(|(binding, resource)| wgpu::BindGroupEntry { binding: binding as u32, resource: resource.clone() })
            .collect();

        device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
    }
}
