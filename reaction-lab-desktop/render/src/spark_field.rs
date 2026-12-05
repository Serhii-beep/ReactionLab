use glam::Vec4;

use crate::compute_entries::{compute_pipeline, storage_buffer_entry, volume_entry};
use crate::gas_box::GasBox;
use crate::gas_fields::GasFields;
use crate::layout_entries::uniform_entry;
use crate::matter::ROOM_TEMPERATURE_KELVIN;
use crate::packed_spark_launch::PackedSparkLaunch;
use crate::spark_launch::SparkLaunch;
use crate::spark_settings::SparkSettings;
use crate::uniform_slots::UniformSlots;

pub(crate) struct SparkField {
    step_pipeline: wgpu::ComputePipeline,
    step_layout: wgpu::BindGroupLayout,
    field_sampler: wgpu::Sampler,
    settings: UniformSlots<SparkSettings>,
    launches: wgpu::Buffer,
    states: [wgpu::Buffer; 2],
    current: usize,
    kept: Vec<(f64, wgpu::Buffer)>,
    still_air: wgpu::TextureView,
    ambient_kelvin: f64,
}

impl SparkField {
    const STATE_BYTES: u64 = 32;
    const BEFORE_EVERY_LAUNCH_SECONDS: f64 = -1e9;
    const TOLERANCE_SECONDS: f64 = 1e-6;
    const FIRST_SETTINGS_SLOTS: usize = 256;

    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let step_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("spark step"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::COMPUTE, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                storage_buffer_entry(2, wgpu::ShaderStages::COMPUTE, true),
                storage_buffer_entry(3, wgpu::ShaderStages::COMPUTE, true),
                storage_buffer_entry(4, wgpu::ShaderStages::COMPUTE, false),
                volume_entry(5, wgpu::TextureSampleType::Float { filterable: true }),
                volume_entry(6, wgpu::TextureSampleType::Float { filterable: true }),
            ],
        });
        let source = [
            include_str!("shaders/spark_types.wgsl"),
            include_str!("shaders/spark_step.wgsl"),
            include_str!("shaders/gas_grid.wgsl"),
        ]
        .concat();
        let states = std::array::from_fn(|_| Self::state_buffer(device));
        let still_air = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("still air"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D3,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            step_pipeline: compute_pipeline(device, "spark step", &source, &step_layout, &[]),
            step_layout,
            field_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("spark air"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            settings: UniformSlots::new(device, "spark settings", Self::FIRST_SETTINGS_SLOTS),
            launches: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("spark launches"),
                size: (SparkLaunch::SLOTS * size_of::<PackedSparkLaunch>()) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            states,
            current: 0,
            kept: Vec::new(),
            still_air,
            ambient_kelvin: ROOM_TEMPERATURE_KELVIN,
        }
    }

    pub(crate) fn launches(&self) -> &wgpu::Buffer {
        &self.launches
    }

    pub(crate) fn states(&self) -> &[wgpu::Buffer; 2] {
        &self.states
    }

    pub(crate) fn current(&self) -> usize {
        self.current
    }

    pub(crate) fn reserve(&mut self, device: &wgpu::Device, slots: usize) {
        self.settings.reserve(device, slots);
    }

    pub(crate) fn upload(&mut self, queue: &wgpu::Queue) {
        self.settings.upload(queue);
    }

    pub(crate) fn load(&mut self, queue: &wgpu::Queue, launches: &[SparkLaunch], ambient_kelvin: f64) {
        let packed: Vec<PackedSparkLaunch> =
            (0..SparkLaunch::SLOTS).map(|slot| PackedSparkLaunch::of(launches.get(slot))).collect();

        self.ambient_kelvin = ambient_kelvin;
        queue.write_buffer(&self.launches, 0, bytemuck::cast_slice(&packed));
    }

    pub(crate) fn reset(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
        self.step(device, encoder, Self::BEFORE_EVERY_LAUNCH_SECONDS, 0.0, None);
    }

    pub(crate) fn step(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        seconds: f64,
        step_seconds: f64,
        air: Option<(&GasFields, &GasBox)>,
    ) {
        let settings = SparkSettings {
            grid: Vec4::new(air.map_or(1.0, |(fields, _)| fields.voxels_per_side as f32), 0.0, 0.0, 0.0),
            timing: Vec4::new(
                seconds as f32,
                step_seconds as f32,
                if air.is_some() { 1.0 } else { 0.0 },
                self.ambient_kelvin as f32,
            ),
            origin: air.map_or(Vec4::new(0.0, 0.0, 0.0, 1.0), |(_, gas_box)| {
                gas_box.origin.as_vec3().extend(gas_box.voxel_size as f32)
            }),
        };
        let offset = self.settings.push(&settings);
        let (air_velocity, air_scalars) = air.map_or((&self.still_air, &self.still_air), |(fields, _)| {
            (&fields.velocity.read().view, &fields.scalars.read().view)
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("spark step"),
            layout: &self.step_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.settings.binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.field_sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: self.launches.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: self.states[self.current].as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: self.states[1 - self.current].as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(air_velocity) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(air_scalars) },
            ],
        });
        {
            let mut compute = encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("spark step"), timestamp_writes: None });

            compute.set_pipeline(&self.step_pipeline);
            compute.set_bind_group(0, &bind_group, &[offset]);
            compute.dispatch_workgroups((SparkLaunch::SLOTS as u32).div_ceil(64), 1, 1);
        }

        self.current = 1 - self.current;
    }

    pub(crate) fn keep(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, seconds: f64) {
        let copy = Self::state_buffer(device);

        encoder.copy_buffer_to_buffer(&self.states[self.current], 0, &copy, 0, copy.size());
        self.kept.retain(|(kept_seconds, _)| (kept_seconds - seconds).abs() > Self::TOLERANCE_SECONDS);
        self.kept.push((seconds, copy));
    }

    pub(crate) fn resume(&mut self, encoder: &mut wgpu::CommandEncoder, seconds: f64) {
        let Some((_, kept)) =
            self.kept.iter().find(|(kept_seconds, _)| (kept_seconds - seconds).abs() <= Self::TOLERANCE_SECONDS)
        else {
            return;
        };

        encoder.copy_buffer_to_buffer(kept, 0, &self.states[1 - self.current], 0, kept.size());
        self.current = 1 - self.current;
    }

    pub(crate) fn forget(&mut self) {
        self.kept.clear();
    }

    fn state_buffer(device: &wgpu::Device) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("spark states"),
            size: SparkLaunch::SLOTS as u64 * Self::STATE_BYTES,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
}
