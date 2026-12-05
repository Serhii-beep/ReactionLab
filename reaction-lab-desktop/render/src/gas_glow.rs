use std::f64::consts::PI;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use glam::DVec3;

use crate::compute_entries::{compute_pipeline, stage_texture_entry, storage_buffer_entry, volume_entry};
use crate::gas_box::GasBox;
use crate::gas_solver::GasSolver;
use crate::glow_request::GlowRequest;
use crate::glow_source::GlowSource;
use crate::incandescence_table::IncandescenceTable;
use crate::layout_entries::uniform_entry;
use crate::luminance::luminance_of;

pub(crate) struct GasGlow {
    cells_pipeline: wgpu::ComputePipeline,
    reduce_pipeline: wgpu::ComputePipeline,
    cells_layout: wgpu::BindGroupLayout,
    reduce_layout: wgpu::BindGroupLayout,
    incandescence: IncandescenceTable,
    sums: Option<[wgpu::Buffer; 3]>,
    reduce_sides: [wgpu::Buffer; 2],
    cells_per_side: u32,
    readback: wgpu::Buffer,
    readback_state: Arc<AtomicU8>,
    waiting: Option<GlowRequest>,
    pending: Option<(GlowRequest, u64)>,
    needs_mapping: bool,
    generation: u64,
    forgotten: bool,
}

impl GasGlow {
    const BLOCKS_PER_SIDE: u32 = 4;
    const CELL_VOXELS: u32 = 4;
    const GROUP_CELLS: u32 = 4;
    const DIMMEST_LUMINANCE: f64 = 1e-3;
    const WAITING_FOR_READBACK: u8 = 0;
    const READBACK_MAPPED: u8 = 1;
    const READBACK_FAILED: u8 = 2;

    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let cells_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gas glow cells"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::COMPUTE, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                volume_entry(2, wgpu::TextureSampleType::Float { filterable: true }),
                stage_texture_entry(
                    3,
                    wgpu::ShaderStages::COMPUTE,
                    wgpu::TextureSampleType::Float { filterable: false },
                ),
                storage_buffer_entry(4, wgpu::ShaderStages::COMPUTE, false),
            ],
        });
        let reduce_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gas glow reduce"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::COMPUTE, false),
                storage_buffer_entry(1, wgpu::ShaderStages::COMPUTE, true),
                storage_buffer_entry(2, wgpu::ShaderStages::COMPUTE, false),
            ],
        });
        let cells_source = [
            include_str!("shaders/gas_settings.wgsl"),
            include_str!("shaders/gas_grid.wgsl"),
            include_str!("shaders/incandescence.wgsl"),
            include_str!("shaders/glow_cells.wgsl"),
        ]
        .concat();
        let reduce_side = |label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };

        Self {
            cells_pipeline: compute_pipeline(device, "gas glow cells", &cells_source, &cells_layout, &[]),
            reduce_pipeline: compute_pipeline(
                device,
                "gas glow reduce",
                include_str!("shaders/glow_reduce.wgsl"),
                &reduce_layout,
                &[],
            ),
            cells_layout,
            reduce_layout,
            incandescence: IncandescenceTable::new(device, queue, 1.0),
            sums: None,
            reduce_sides: [reduce_side("gas glow groups"), reduce_side("gas glow blocks")],
            cells_per_side: 0,
            readback: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("gas glow readback"),
                size: u64::from(Self::BLOCKS_PER_SIDE.pow(3)) * 16,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            readback_state: Arc::new(AtomicU8::new(Self::WAITING_FOR_READBACK)),
            waiting: None,
            pending: None,
            needs_mapping: false,
            generation: 0,
            forgotten: false,
        }
    }

    pub(crate) fn awaiting(&self) -> bool {
        self.pending.is_some() || self.waiting.is_some()
    }

    pub(crate) fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    pub(crate) fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, gas_box: &GasBox) {
        let cells_per_side = gas_box.voxels_per_side / Self::CELL_VOXELS;
        let groups_per_side = cells_per_side / Self::GROUP_CELLS;

        self.incandescence.write(queue, gas_box.emissivity());

        if self.cells_per_side != cells_per_side {
            let sums = |label, side: u32| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: u64::from(side.pow(3)) * 16,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                })
            };

            self.sums = Some([
                sums("gas glow cells", cells_per_side),
                sums("gas glow groups", groups_per_side),
                sums("gas glow blocks", Self::BLOCKS_PER_SIDE),
            ]);
            self.cells_per_side = cells_per_side;
        }

        queue.write_buffer(&self.reduce_sides[0], 0, bytemuck::cast_slice(&[cells_per_side, groups_per_side, 0, 0]));
        queue.write_buffer(
            &self.reduce_sides[1],
            0,
            bytemuck::cast_slice(&[groups_per_side, Self::BLOCKS_PER_SIDE, 0, 0]),
        );
        self.forget();
    }

    pub(crate) fn measure(&mut self, request: GlowRequest) {
        self.waiting = Some(request);
    }

    pub(crate) fn forget(&mut self) {
        self.generation += 1;
        self.waiting = None;
        self.forgotten = true;
    }

    pub(crate) fn issue(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        solver: &GasSolver,
        settings_offset: u32,
    ) {
        let (Some(request), None, Some(sums), Some(fields)) = (self.waiting, self.pending, &self.sums, solver.fields())
        else {
            return;
        };
        let cells_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gas glow cells"),
            layout: &self.cells_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: solver.settings().binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(solver.field_sampler()) },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&fields.scalars.read().view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&self.incandescence.view),
                },
                wgpu::BindGroupEntry { binding: 4, resource: sums[0].as_entire_binding() },
            ],
        });
        let reduce_bind_group = |step: usize| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("gas glow reduce"),
                layout: &self.reduce_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.reduce_sides[step].as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: sums[step].as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 2, resource: sums[step + 1].as_entire_binding() },
                ],
            })
        };
        let groups_per_side = self.cells_per_side / Self::GROUP_CELLS;

        {
            let mut compute = encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("gas glow"), timestamp_writes: None });

            compute.set_pipeline(&self.cells_pipeline);
            compute.set_bind_group(0, &cells_bind_group, &[settings_offset]);
            compute.dispatch_workgroups(
                self.cells_per_side.div_ceil(4),
                self.cells_per_side.div_ceil(4),
                self.cells_per_side.div_ceil(4),
            );
            compute.set_pipeline(&self.reduce_pipeline);

            for (step, side) in [groups_per_side, Self::BLOCKS_PER_SIDE].into_iter().enumerate() {
                compute.set_bind_group(0, &reduce_bind_group(step), &[]);
                compute.dispatch_workgroups(side.div_ceil(4), side.div_ceil(4), side.div_ceil(4));
            }
        }

        encoder.copy_buffer_to_buffer(&sums[2], 0, &self.readback, 0, self.readback.size());
        self.waiting = None;
        self.pending = Some((request, self.generation));
        self.needs_mapping = true;
    }

    pub(crate) fn after_submit(&mut self) {
        if !std::mem::take(&mut self.needs_mapping) {
            return;
        }

        let state = Arc::clone(&self.readback_state);

        state.store(Self::WAITING_FOR_READBACK, Ordering::Release);
        self.readback.slice(..).map_async(wgpu::MapMode::Read, move |result| {
            state.store(if result.is_ok() { Self::READBACK_MAPPED } else { Self::READBACK_FAILED }, Ordering::Release);
        });
    }

    pub(crate) fn poll(&mut self) -> Option<Vec<GlowSource>> {
        let mut sources = std::mem::take(&mut self.forgotten).then(Vec::new);
        let Some((request, generation)) = self.pending else {
            return sources;
        };

        match self.readback_state.load(Ordering::Acquire) {
            Self::READBACK_MAPPED => {
                let texels: Option<Vec<f32>> = self
                    .readback
                    .slice(..)
                    .get_mapped_range()
                    .ok()
                    .map(|mapped| bytemuck::pod_collect_to_vec::<u8, f32>(&mapped[..]));

                self.readback.unmap();
                self.pending = None;

                if let Some(texels) = texels
                    && generation == self.generation
                {
                    sources = Some(Self::sources_of(&texels, request));
                }
            }
            Self::READBACK_FAILED => self.pending = None,
            _ => {}
        }

        sources
    }

    fn sources_of(texels: &[f32], request: GlowRequest) -> Vec<GlowSource> {
        let blocks = Self::BLOCKS_PER_SIDE as usize;
        let block_side = request.side_angstrom / f64::from(Self::BLOCKS_PER_SIDE);
        let radius = block_side * (3.0 / (4.0 * PI)).cbrt();

        (0..blocks.pow(3))
            .filter_map(|index| {
                let texel = &texels[index * 4..index * 4 + 4];
                let absorption_depth = (f64::from(texel[3]) / block_side.powi(3)) * radius;
                let scale = request.visible_share / (PI * radius.powi(2) * (1.0 + (4.0 / 3.0) * absorption_depth));
                let radiance = [0, 1, 2].map(|channel| f64::from(texel[channel]) * scale);
                let block = DVec3::new(
                    (index % blocks) as f64,
                    ((index / blocks) % blocks) as f64,
                    (index / (blocks * blocks)) as f64,
                );

                (luminance_of(radiance) * radius.powi(2) > Self::DIMMEST_LUMINANCE).then(|| GlowSource {
                    place: (block + 0.5) * block_side + request.origin,
                    radius,
                    radiance,
                })
            })
            .collect()
    }
}
