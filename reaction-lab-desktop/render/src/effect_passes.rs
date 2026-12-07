use crate::QualityTier;
use crate::detail_noise::DetailNoise;
use crate::effect_work::EffectWork;
use crate::gas_box::GasBox;
use crate::gas_glow::GasGlow;
use crate::gas_settings::GasSettings;
use crate::gas_snapshots::GasSnapshots;
use crate::gas_solver::GasSolver;
use crate::gas_volume::GasVolume;
use crate::glow_request::GlowRequest;
use crate::glow_source::GlowSource;
use crate::incandescence_table::IncandescenceTable;
use crate::scene_camera::SceneCamera;
use crate::spark_field::SparkField;
use crate::spark_streaks::SparkStreaks;
use crate::volume_sources::VolumeSources;

pub(crate) struct EffectPasses {
    frame_layout: wgpu::BindGroupLayout,
    linear_sampler: wgpu::Sampler,
    solver: Option<GasSolver>,
    snapshots: GasSnapshots,
    glow: Option<GasGlow>,
    noise: Option<DetailNoise>,
    volume: Option<GasVolume>,
    gas_incandescence: Option<IncandescenceTable>,
    gas_box: Option<GasBox>,
    gas_shown: bool,
    visible_share: f64,
    spark_field: Option<SparkField>,
    streaks: Option<SparkStreaks>,
    depth: Option<(wgpu::TextureView, u32, u32)>,
}

impl EffectPasses {
    pub(crate) fn new(frame_layout: &wgpu::BindGroupLayout, linear_sampler: &wgpu::Sampler) -> Self {
        Self {
            frame_layout: frame_layout.clone(),
            linear_sampler: linear_sampler.clone(),
            solver: None,
            snapshots: GasSnapshots::default(),
            glow: None,
            noise: None,
            volume: None,
            gas_incandescence: None,
            gas_box: None,
            gas_shown: false,
            visible_share: 1.0,
            spark_field: None,
            streaks: None,
            depth: None,
        }
    }

    pub(crate) fn awaiting_glow(&self) -> bool {
        self.glow.as_ref().is_some_and(GasGlow::awaiting)
    }

    pub(crate) fn create_gas_and_sparks(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.create_gas(device, queue);
        self.create_sparks(device, queue);
    }

    pub(crate) fn fit(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        depth: Option<(&wgpu::TextureView, u32, u32)>,
    ) {
        self.depth = depth.map(|(view, width, height)| (view.clone(), width, height));

        if let Some(volume) = &mut self.volume {
            match &self.depth {
                Some((view, width, height)) => volume.fit(device, queue, view, *width, *height),
                None => volume.release(),
            }
        }
    }

    pub(crate) fn run(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        work: Vec<EffectWork>,
    ) -> Option<Vec<GlowSource>> {
        let _ = device.poll(wgpu::PollType::Poll);

        if work.is_empty() && !self.glow.as_ref().is_some_and(GasGlow::waiting) {
            return self.glow.as_mut().and_then(GasGlow::poll);
        }

        if work.iter().any(|item| matches!(item, EffectWork::GasReveal { .. })) {
            self.create_gas(device, queue);
        }

        if work.iter().any(|item| matches!(item, EffectWork::SparksLoad { .. })) {
            self.create_sparks(device, queue);
        }

        let gas_slots = 1 + work
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    EffectWork::GasReveal { .. }
                        | EffectWork::GasClear
                        | EffectWork::GasStep { .. }
                        | EffectWork::GasRestoreSnapshot(_)
                        | EffectWork::GasRefresh { .. }
                )
            })
            .count();
        let spark_slots =
            work.iter().filter(|item| matches!(item, EffectWork::SparksReset | EffectWork::SparksStep { .. })).count();

        if let Some(solver) = &mut self.solver {
            solver.reserve(device, gas_slots);
        }

        if let Some(field) = &mut self.spark_field {
            field.reserve(device, spark_slots);
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("effects") });

        for item in work {
            self.apply(device, queue, &mut encoder, item);
        }

        if let (Some(glow), Some(solver), Some(gas_box)) = (&mut self.glow, &mut self.solver, &self.gas_box) {
            let offset = solver.push_settings(&GasSettings::of(gas_box));

            glow.issue(device, &mut encoder, solver, offset);
        }

        if let Some(solver) = &mut self.solver {
            solver.upload(queue);
        }

        if let Some(field) = &mut self.spark_field {
            field.upload(queue);
        }

        queue.submit([encoder.finish()]);

        let glow = self.glow.as_mut()?;

        glow.after_submit();
        glow.poll()
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        camera: &SceneCamera,
        render_size: (u32, u32),
        pixel_ratio: f64,
    ) {
        if let Some(streaks) = &self.streaks {
            streaks.write_size(queue, render_size.0, render_size.1, pixel_ratio);
        }

        let (Some(volume), Some(solver), Some(gas_box), Some(noise), Some(incandescence)) =
            (&mut self.volume, &self.solver, &self.gas_box, &self.noise, &self.gas_incandescence)
        else {
            return;
        };
        let Some(fields) = solver.fields().filter(|_| self.gas_shown) else {
            volume.forget_fields();

            return;
        };

        volume.prepare(
            VolumeSources {
                device,
                fields,
                gas_box,
                noise: &noise.view,
                incandescence: &incandescence.view,
                flow_weight: solver.flow_weight(),
                visible_share: self.visible_share,
            },
            queue,
            camera,
        );
    }

    pub(crate) fn draw_sparks(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        frame_bind_group: &wgpu::BindGroup,
        tier: QualityTier,
    ) {
        if let (Some(streaks), Some(field)) = (&self.streaks, &self.spark_field) {
            streaks.draw(pass, frame_bind_group, tier, field.current());
        }
    }

    pub(crate) fn draw_gas(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        if let Some(volume) = &self.volume
            && self.gas_shown
        {
            volume.draw(encoder, target);
        }
    }

    fn create_gas(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.solver.is_some() {
            return;
        }

        let mut volume = GasVolume::new(device, &self.linear_sampler);

        if let Some((view, width, height)) = &self.depth {
            volume.fit(device, queue, view, *width, *height);
        }

        self.solver = Some(GasSolver::new(device));
        self.glow = Some(GasGlow::new(device, queue));
        self.noise = Some(DetailNoise::new(device, queue));
        self.gas_incandescence = Some(IncandescenceTable::new(device, queue, 1.0));
        self.volume = Some(volume);
    }

    fn create_sparks(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.spark_field.is_some() {
            return;
        }

        let field = SparkField::new(device);

        self.streaks = Some(SparkStreaks::new(device, queue, &self.frame_layout, &field));
        self.spark_field = Some(field);
    }

    fn apply(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        item: EffectWork,
    ) {
        match item {
            EffectWork::GasReveal { voxels_per_side, origin, side_angstrom, look, particle_albedo, ambient_kelvin } => {
                let gas_box = GasBox {
                    voxels_per_side,
                    origin,
                    voxel_size: side_angstrom / f64::from(voxels_per_side),
                    look,
                    particle_albedo: particle_albedo.unwrap_or([1.0; 3]),
                    ambient_kelvin,
                };

                if let Some(solver) = &mut self.solver {
                    solver.allocate(device, voxels_per_side);
                    solver.clear(device, encoder, &gas_box);
                }

                if let Some(volume) = &mut self.volume {
                    volume.forget_fields();
                }

                if let Some(incandescence) = &self.gas_incandescence {
                    incandescence.write(queue, gas_box.emissivity());
                }

                if let Some(glow) = &mut self.glow {
                    glow.prepare(device, queue, &gas_box);
                }

                self.gas_box = Some(gas_box);
                self.gas_shown = true;
                self.visible_share = 1.0;
            }
            EffectWork::GasHide => {
                self.gas_shown = false;

                if let Some(solver) = &mut self.solver {
                    solver.release();
                }

                if let Some(volume) = &mut self.volume {
                    volume.forget_fields();
                }

                if let Some(glow) = &mut self.glow {
                    glow.forget();
                }
            }
            EffectWork::GasClear => {
                if let (Some(solver), Some(gas_box)) = (&mut self.solver, &self.gas_box) {
                    solver.clear(device, encoder, gas_box);
                }
            }
            EffectWork::GasStep { step_seconds, sources, obstacles } => {
                if let (Some(solver), Some(gas_box)) = (&mut self.solver, &self.gas_box) {
                    solver.step(device, encoder, gas_box, step_seconds, &sources, &obstacles);
                }
            }
            EffectWork::GasTakeSnapshot => {
                if let Some(fields) = self.solver.as_ref().and_then(GasSolver::fields) {
                    self.snapshots.take(device, encoder, fields);
                }
            }
            EffectWork::GasRestoreSnapshot(index) => {
                if let (Some(solver), Some(gas_box)) = (&mut self.solver, &self.gas_box) {
                    if let Some(fields) = solver.fields_mut() {
                        self.snapshots.restore(encoder, index, fields);
                    }

                    solver.reset_flow(device, encoder, gas_box);
                }
            }
            EffectWork::GasReleaseSnapshots => self.snapshots.release(),
            EffectWork::GasRefresh { visible_share } => {
                if let (Some(solver), Some(gas_box)) = (&mut self.solver, &self.gas_box) {
                    solver.light(device, encoder, gas_box);

                    if let Some(glow) = &mut self.glow {
                        glow.measure(GlowRequest {
                            origin: gas_box.origin,
                            side_angstrom: gas_box.side_angstrom(),
                            visible_share,
                        });
                    }
                }

                self.visible_share = visible_share;
            }
            EffectWork::SparksLoad { launches, ambient_kelvin } => {
                if let Some(field) = &mut self.spark_field {
                    field.load(queue, &launches, ambient_kelvin);
                }
            }
            EffectWork::SparksReset => {
                if let Some(field) = &mut self.spark_field {
                    field.reset(device, encoder);
                }
            }
            EffectWork::SparksStep { seconds, step_seconds, airflow } => {
                let air = self
                    .solver
                    .as_ref()
                    .and_then(GasSolver::fields)
                    .zip(self.gas_box.as_ref())
                    .filter(|_| airflow && self.gas_shown);

                if let Some(field) = &mut self.spark_field {
                    field.step(device, encoder, seconds, step_seconds, air);
                }
            }
            EffectWork::SparksKeep(seconds) => {
                if let Some(field) = &mut self.spark_field {
                    field.keep(device, encoder, seconds);
                }
            }
            EffectWork::SparksResume(seconds) => {
                if let Some(field) = &mut self.spark_field {
                    field.resume(encoder, seconds);
                }
            }
            EffectWork::SparksForget => {
                if let Some(field) = &mut self.spark_field {
                    field.forget();
                }
            }
            EffectWork::SparksShow(count) => {
                if let Some(streaks) = &mut self.streaks {
                    streaks.show(count);
                }
            }
            EffectWork::SparksHide => {
                if let Some(streaks) = &mut self.streaks {
                    streaks.show(0);
                }
            }
        }
    }
}
