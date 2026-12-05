use std::collections::HashMap;

use crate::compute_entries::{compute_pipeline, storage_volume_entry, volume_entry};
use crate::gas_box::GasBox;
use crate::gas_fields::GasFields;
use crate::gas_obstacle::GasObstacle;
use crate::gas_pass::GasPass;
use crate::gas_settings::GasSettings;
use crate::gas_source::GasSource;
use crate::layout_entries::uniform_entry;
use crate::uniform_slots::UniformSlots;

pub(crate) struct GasSolver {
    pipelines: Vec<wgpu::ComputePipeline>,
    layouts: Vec<wgpu::BindGroupLayout>,
    clear_color: (wgpu::ComputePipeline, wgpu::BindGroupLayout),
    clear_pressure: (wgpu::ComputePipeline, wgpu::BindGroupLayout),
    field_sampler: wgpu::Sampler,
    settings: UniformSlots<GasSettings>,
    fields: Option<GasFields>,
    bind_groups: HashMap<(GasPass, u8), wgpu::BindGroup>,
    flow_seconds: f64,
}

impl GasSolver {
    pub(crate) const WORKGROUP_SIDE: u32 = 4;
    const PRESSURE_ITERATIONS: usize = 24;
    const FLOW_PERIOD_SECONDS: f64 = 1.1;
    const FIRST_SETTINGS_SLOTS: usize = 64;

    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let layouts: Vec<wgpu::BindGroupLayout> =
            GasPass::ALL.iter().map(|&pass| Self::layout_of(device, pass)).collect();
        let pipelines = GasPass::ALL
            .iter()
            .zip(&layouts)
            .map(|(&pass, layout)| compute_pipeline(device, pass.label(), &pass.source(), layout, pass.constants()))
            .collect();

        Self {
            pipelines,
            layouts,
            clear_color: Self::clear_pipeline(
                device,
                "gas clear color",
                include_str!("shaders/gas_clear_color.wgsl"),
                wgpu::TextureFormat::Rgba16Float,
            ),
            clear_pressure: Self::clear_pipeline(
                device,
                "gas clear pressure",
                include_str!("shaders/gas_clear_pressure.wgsl"),
                wgpu::TextureFormat::R32Float,
            ),
            field_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("gas field"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            settings: UniformSlots::new(device, "gas settings", Self::FIRST_SETTINGS_SLOTS),
            fields: None,
            bind_groups: HashMap::new(),
            flow_seconds: 0.0,
        }
    }

    pub(crate) fn fields(&self) -> Option<&GasFields> {
        self.fields.as_ref()
    }

    pub(crate) fn fields_mut(&mut self) -> Option<&mut GasFields> {
        self.fields.as_mut()
    }

    pub(crate) fn field_sampler(&self) -> &wgpu::Sampler {
        &self.field_sampler
    }

    pub(crate) fn settings(&self) -> &UniformSlots<GasSettings> {
        &self.settings
    }

    pub(crate) fn flow_weight(&self) -> f64 {
        1.0 - (2.0 * ((self.flow_seconds / Self::FLOW_PERIOD_SECONDS) % 1.0) - 1.0).abs()
    }

    pub(crate) fn reserve(&mut self, device: &wgpu::Device, slots: usize) {
        if self.settings.reserve(device, slots) {
            self.bind_groups.clear();
        }
    }

    pub(crate) fn push_settings(&mut self, settings: &GasSettings) -> u32 {
        self.settings.push(settings)
    }

    pub(crate) fn upload(&mut self, queue: &wgpu::Queue) {
        self.settings.upload(queue);
    }

    pub(crate) fn allocate(&mut self, device: &wgpu::Device, side: u32) {
        if self.fields.as_ref().is_none_or(|fields| fields.voxels_per_side != side) {
            self.fields = Some(GasFields::new(device, side));
            self.bind_groups.clear();
        }
    }

    pub(crate) fn release(&mut self) {
        self.fields = None;
        self.bind_groups.clear();
    }

    pub(crate) fn clear(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, gas_box: &GasBox) {
        if let Some(fields) = &self.fields {
            let groups = fields.voxels_per_side / Self::WORKGROUP_SIDE;
            let targets = fields
                .cleared_color_fields()
                .into_iter()
                .map(|field| (&self.clear_color, field))
                .chain(fields.cleared_pressure_fields().into_iter().map(|field| (&self.clear_pressure, field)));
            let mut compute = encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("gas clear"), timestamp_writes: None });

            for ((pipeline, layout), field) in targets {
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("gas clear"),
                    layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&field.view),
                    }],
                });

                compute.set_pipeline(pipeline);
                compute.set_bind_group(0, &bind_group, &[]);
                compute.dispatch_workgroups(groups, groups, groups);
            }
        }

        self.reset_flow(device, encoder, gas_box);
    }

    pub(crate) fn reset_flow(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, gas_box: &GasBox) {
        let offset = self.settings.push(&GasSettings::of(gas_box).resetting());

        self.flow_seconds = 0.0;
        self.run_passes(
            device,
            encoder,
            "gas flow reset",
            &[
                GasPass::CarryCoordinatesA,
                GasPass::CarryCoordinatesB,
                GasPass::CarryCoordinatesA,
                GasPass::CarryCoordinatesB,
            ],
            offset,
        );
    }

    pub(crate) fn step(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        gas_box: &GasBox,
        step_seconds: f64,
        sources: &[GasSource],
        obstacles: &[GasObstacle],
    ) {
        let before = self.flow_seconds / Self::FLOW_PERIOD_SECONDS;
        let after = (self.flow_seconds + step_seconds) / Self::FLOW_PERIOD_SECONDS;
        let resets = [after.floor() > before.floor(), (after + 0.5).floor() > (before + 0.5).floor()];
        let settings = GasSettings::of(gas_box).stepping(gas_box, step_seconds, sources, obstacles, resets);
        let offset = self.settings.push(&settings);
        let mut passes = vec![
            GasPass::EstimateScalars,
            GasPass::AdvectScalars,
            GasPass::AdvectVelocity,
            GasPass::Curl,
            GasPass::Forces,
            GasPass::Divergence,
        ];

        self.flow_seconds += step_seconds;
        passes.extend([GasPass::Jacobi; Self::PRESSURE_ITERATIONS]);
        passes.extend([GasPass::Project, GasPass::CarryCoordinatesA, GasPass::CarryCoordinatesB]);
        self.run_passes(device, encoder, "gas step", &passes, offset);
    }

    pub(crate) fn light(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, gas_box: &GasBox) {
        let offset = self.settings.push(&GasSettings::of(gas_box));

        self.run_passes(device, encoder, "gas lighting", &[GasPass::Lighting], offset);
    }

    fn run_passes(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        label: &str,
        passes: &[GasPass],
        settings_offset: u32,
    ) {
        let Some(fields) = &mut self.fields else {
            return;
        };
        let groups = fields.voxels_per_side / Self::WORKGROUP_SIDE;
        let mut compute =
            encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some(label), timestamp_writes: None });

        for &pass in passes {
            let index = pass as usize;
            let bind_group = self.bind_groups.entry((pass, fields.parity())).or_insert_with(|| {
                let (inputs, output) = fields.bindings_of(pass);
                let mut entries = vec![
                    wgpu::BindGroupEntry { binding: 0, resource: self.settings.binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.field_sampler) },
                ];

                entries.extend(inputs.iter().chain([&output]).enumerate().map(|(slot, view)| wgpu::BindGroupEntry {
                    binding: slot as u32 + 2,
                    resource: wgpu::BindingResource::TextureView(view),
                }));
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(pass.label()),
                    layout: &self.layouts[index],
                    entries: &entries,
                })
            });

            compute.set_pipeline(&self.pipelines[index]);
            compute.set_bind_group(0, &*bind_group, &[settings_offset]);
            compute.dispatch_workgroups(groups, groups, groups);
            fields.swap_after(pass);
        }
    }

    fn layout_of(device: &wgpu::Device, pass: GasPass) -> wgpu::BindGroupLayout {
        let inputs = pass.filterable_inputs();
        let mut entries = vec![
            uniform_entry(0, wgpu::ShaderStages::COMPUTE, true),
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ];

        entries.extend(
            inputs.iter().enumerate().map(|(slot, &filterable)| {
                volume_entry(slot as u32 + 2, wgpu::TextureSampleType::Float { filterable })
            }),
        );
        entries.push(storage_volume_entry(inputs.len() as u32 + 2, pass.output_format()));

        device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(pass.label()), entries: &entries })
    }

    fn clear_pipeline(
        device: &wgpu::Device,
        label: &str,
        source: &str,
        format: wgpu::TextureFormat,
    ) -> (wgpu::ComputePipeline, wgpu::BindGroupLayout) {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &[storage_volume_entry(0, format)],
        });

        (compute_pipeline(device, label, source, &layout, &[]), layout)
    }
}
