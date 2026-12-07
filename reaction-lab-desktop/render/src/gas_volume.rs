use std::collections::HashMap;

use glam::Vec4;

use crate::Look;
use crate::frame_targets::FrameTargets;
use crate::fullscreen_pass::{cleared, fullscreen_pipeline};
use crate::gas_settings::GasSettings;
use crate::gas_volume_settings::GasVolumeSettings;
use crate::layout_entries::{sampler_entry, uniform_entry};
use crate::lighting_rig::LightingRig;
use crate::render_target::{RenderTarget, render_target};
use crate::scene_camera::SceneCamera;
use crate::volume_sources::VolumeSources;

pub(crate) struct GasVolume {
    march_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    march_layout: wgpu::BindGroupLayout,
    composite_layout: wgpu::BindGroupLayout,
    settings: wgpu::Buffer,
    frame_size: wgpu::Buffer,
    field_sampler: wgpu::Sampler,
    noise_sampler: wgpu::Sampler,
    linear_sampler: wgpu::Sampler,
    march_target: Option<(RenderTarget, u32, u32)>,
    depth: Option<wgpu::TextureView>,
    composite_bind_group: Option<wgpu::BindGroup>,
    march_bind_groups: HashMap<u8, wgpu::BindGroup>,
    current_parity: Option<u8>,
}

impl GasVolume {
    const MARCH_RESOLUTION_SCALE: f64 = 0.5;
    const KEY_LIGHT_SHARE: f64 = 0.4;
    const SKY_LIGHT_SHARE: f64 = 0.55;
    const KEY_LIGHT_COLOR: [f64; 3] = [1.0, 0.95, 0.88];
    const SKY_LIGHT_COLOR: [f64; 3] = [0.94, 0.98, 1.06];

    pub(crate) fn new(device: &wgpu::Device, linear_sampler: &wgpu::Sampler) -> Self {
        let filterable = wgpu::TextureSampleType::Float { filterable: true };
        let fragment_volume = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: filterable,
                view_dimension: wgpu::TextureViewDimension::D3,
                multisampled: false,
            },
            count: None,
        };
        let fragment_texture = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let march_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gas march"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::FRAGMENT, false),
                sampler_entry(1, wgpu::SamplerBindingType::Filtering),
                sampler_entry(2, wgpu::SamplerBindingType::Filtering),
                fragment_volume(3),
                fragment_volume(4),
                fragment_volume(5),
                fragment_volume(6),
                fragment_volume(7),
                fragment_texture(8, wgpu::TextureSampleType::Float { filterable: false }),
                fragment_texture(9, wgpu::TextureSampleType::Float { filterable: false }),
            ],
        });
        let composite_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gas composite"),
            entries: &[
                fragment_texture(0, filterable),
                sampler_entry(1, wgpu::SamplerBindingType::Filtering),
                uniform_entry(2, wgpu::ShaderStages::FRAGMENT, false),
            ],
        });
        let march_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gas march"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    include_str!("shaders/fullscreen.wgsl"),
                    include_str!("shaders/webgl_space.wgsl"),
                    include_str!("shaders/gas_march.wgsl"),
                    include_str!("shaders/gas_grid.wgsl"),
                    include_str!("shaders/gas_vapor.wgsl"),
                    include_str!("shaders/incandescence.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let composite_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gas composite"),
            source: wgpu::ShaderSource::Wgsl(
                [
                    include_str!("shaders/fullscreen.wgsl"),
                    include_str!("shaders/webgl_space.wgsl"),
                    include_str!("shaders/gas_composite.wgsl"),
                ]
                .concat()
                .into(),
            ),
        });
        let composite_blend = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::OneMinusDstAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let uniform = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };

        Self {
            march_pipeline: fullscreen_pipeline(
                device,
                &march_shader,
                "march_main",
                &march_layout,
                &[Some(FrameTargets::HDR_FORMAT.into())],
                &[],
            ),
            composite_pipeline: fullscreen_pipeline(
                device,
                &composite_shader,
                "composite_main",
                &composite_layout,
                &[Some(wgpu::ColorTargetState {
                    format: FrameTargets::HDR_FORMAT,
                    blend: Some(composite_blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                &[],
            ),
            march_layout,
            composite_layout,
            settings: uniform("gas volume", size_of::<GasVolumeSettings>() as u64),
            frame_size: uniform("gas composite size", 16),
            field_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("gas volume field"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            noise_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("gas volume noise"),
                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::Repeat,
                address_mode_w: wgpu::AddressMode::Repeat,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            linear_sampler: linear_sampler.clone(),
            march_target: None,
            depth: None,
            composite_bind_group: None,
            march_bind_groups: HashMap::new(),
            current_parity: None,
        }
    }

    pub(crate) fn fit(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        depth: &wgpu::TextureView,
        width: u32,
        height: u32,
    ) {
        let scaled = |size: u32| ((f64::from(size) * Self::MARCH_RESOLUTION_SCALE).ceil() as u32).max(1);
        let (march_width, march_height) = (scaled(width), scaled(height));
        let march_view = render_target(device, "gas march", march_width, march_height, FrameTargets::HDR_FORMAT, 1);

        queue.write_buffer(&self.frame_size, 0, bytemuck::bytes_of(&Vec4::new(width as f32, height as f32, 0.0, 0.0)));
        self.composite_bind_group = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gas composite"),
            layout: &self.composite_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&march_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.linear_sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: self.frame_size.as_entire_binding() },
            ],
        }));
        self.march_target = Some((march_view, march_width, march_height));
        self.depth = Some(depth.clone());
        self.march_bind_groups.clear();
    }

    pub(crate) fn release(&mut self) {
        self.march_target = None;
        self.depth = None;
        self.composite_bind_group = None;
        self.march_bind_groups.clear();
    }

    pub(crate) fn forget_fields(&mut self) {
        self.march_bind_groups.clear();
        self.current_parity = None;
    }

    pub(crate) fn prepare(&mut self, sources: VolumeSources<'_>, queue: &wgpu::Queue, camera: &SceneCamera) {
        let (Some((_, march_width, march_height)), Some(depth)) = (&self.march_target, &self.depth) else {
            self.current_parity = None;

            return;
        };
        let VolumeSources { device, fields, gas_box, noise, incandescence, flow_weight, visible_share } = sources;
        let parity = fields.parity();

        self.march_bind_groups.entry(parity).or_insert_with(|| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("gas march"),
                layout: &self.march_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.settings.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.field_sampler) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.noise_sampler) },
                    Self::view_entry(3, &fields.scalars.read().view),
                    Self::view_entry(4, &fields.lighting.view),
                    Self::view_entry(5, &fields.coordinates_a.read().view),
                    Self::view_entry(6, &fields.coordinates_b.read().view),
                    Self::view_entry(7, noise),
                    Self::view_entry(8, depth),
                    Self::view_entry(9, incandescence),
                ],
            })
        });

        let flame_light = gas_box.look.flame_light();
        let albedo = gas_box.particle_albedo;
        let shared = |color: [f64; 3], share: f64| {
            let scale = share * Look::LIT_WHITE_LUMINANCE;

            Vec4::new((color[0] * scale) as f32, (color[1] * scale) as f32, (color[2] * scale) as f32, 0.0)
        };
        let settings = GasVolumeSettings {
            projection_inverse: camera.projection().inverse().as_mat4(),
            camera_world: camera.view().inverse().as_mat4(),
            grid: Vec4::new(gas_box.voxels_per_side as f32, 0.0, gas_box.voxel_size as f32, 0.0),
            origin: gas_box.origin.as_vec3().extend(flow_weight as f32),
            mist: Vec4::new(
                GasSettings::CONDENSATION_KELVIN[0],
                GasSettings::CONDENSATION_KELVIN[1],
                gas_box.ambient_kelvin as f32,
                GasSettings::MIST_EXTINCTION_PER_ANGSTROM,
            ),
            light: LightingRig::key_direction().extend(visible_share as f32),
            camera: Vec4::new(
                SceneCamera::NEAR as f32,
                SceneCamera::FAR as f32,
                *march_width as f32,
                *march_height as f32,
            ),
            key_light: shared(Self::KEY_LIGHT_COLOR, Self::KEY_LIGHT_SHARE),
            sky_light: shared(Self::SKY_LIGHT_COLOR, Self::SKY_LIGHT_SHARE),
            flame_light: Vec4::new(flame_light[0] as f32, flame_light[1] as f32, flame_light[2] as f32, 0.0),
            particle_albedo: Vec4::new(albedo[0] as f32, albedo[1] as f32, albedo[2] as f32, 0.0),
        };

        queue.write_buffer(&self.settings, 0, bytemuck::bytes_of(&settings));
        self.current_parity = Some(parity);
    }

    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        let (Some(parity), Some((march_view, _, _)), Some(composite_bind_group)) =
            (self.current_parity, &self.march_target, &self.composite_bind_group)
        else {
            return;
        };
        let Some(march_bind_group) = self.march_bind_groups.get(&parity) else {
            return;
        };

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("gas march"),
                color_attachments: &[cleared(march_view, wgpu::Color::TRANSPARENT)],
                ..Default::default()
            });

            pass.set_pipeline(&self.march_pipeline);
            pass.set_bind_group(0, march_bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gas composite"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });

        pass.set_pipeline(&self.composite_pipeline);
        pass.set_bind_group(0, composite_bind_group, &[]);
        pass.draw(0..3, 0..1);
    }

    fn view_entry(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
        wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(view) }
    }
}
