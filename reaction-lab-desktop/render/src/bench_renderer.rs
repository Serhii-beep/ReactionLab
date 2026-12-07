use std::cell::Cell;

use glam::Vec4;

use crate::ambient_occlusion::{AmbientOcclusion, OcclusionView};
use crate::bench_frame::BenchFrame;
use crate::bloom::Bloom;
use crate::bond_cylinders::BondCylinders;
use crate::bond_piece::BondPiece;
use crate::canvas_pass::CanvasPass;
use crate::depth_of_field::DepthOfField;
use crate::depth_resolve::DepthResolve;
use crate::dfg_texture::DfgTexture;
use crate::effect_passes::EffectPasses;
use crate::environment_map::EnvironmentMap;
use crate::frame_overlay::FrameOverlay;
use crate::frame_targets::FrameTargets;
use crate::gpu_timer::GpuTimer;
use crate::ground::Ground;
use crate::label_glyphs::LabelGlyphs;
use crate::layout_entries::{sampler_entry, texture_entry, uniform_entry};
use crate::lookup_textures::LookupTextures;
use crate::outline_hulls::OutlineHulls;
use crate::output_pass::OutputPass;
use crate::shadow_caster_state::ShadowCasterState;
use crate::shadow_map::ShadowMap;
use crate::smaa::Smaa;
use crate::sphere_impostors::SphereImpostors;
use crate::symmetry_guides::SymmetryGuides;
use crate::{
    BenchArea, BenchCamera, BenchScene, FrameOutcome, GpuContext, LevelOfDetail, Look, QualityTier, SceneSurface,
};

pub struct BenchRenderer {
    targets: FrameTargets,
    area: BenchArea,
    frame: wgpu::Buffer,
    frame_bind_group: wgpu::BindGroup,
    ground: Ground,
    shadow_map: ShadowMap,
    spheres: SphereImpostors,
    cylinders: BondCylinders,
    outline_hulls: OutlineHulls,
    symmetry: SymmetryGuides,
    label_glyphs: LabelGlyphs,
    uploaded_revision: Option<u64>,
    depth_resolve: DepthResolve,
    occlusion: AmbientOcclusion,
    depth_of_field: DepthOfField,
    focus_active: bool,
    effects: EffectPasses,
    bloom: Bloom,
    smaa: Smaa,
    output_pass: OutputPass,
    canvas_pass: CanvasPass,
    timer: Option<GpuTimer>,
}

impl BenchRenderer {
    pub fn new(
        gpu: &GpuContext,
        area: BenchArea,
        resolution_scale: f64,
        tier: QualityTier,
        output_format: wgpu::TextureFormat,
    ) -> Self {
        let device = &gpu.device;
        let linear_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let nearest_sampler =
            device.create_sampler(&wgpu::SamplerDescriptor { label: Some("nearest"), ..Default::default() });
        let dfg = DfgTexture::new(device, &gpu.queue);
        let environment = EnvironmentMap::room(device, &gpu.queue, &dfg.view, &linear_sampler);
        let lookup = LookupTextures::new(device, &gpu.queue);
        let shadow_map = ShadowMap::new(device);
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
                sampler_entry(2, wgpu::SamplerBindingType::Filtering),
                texture_entry(3, wgpu::TextureSampleType::Float { filterable: true }),
                texture_entry(4, wgpu::TextureSampleType::Depth),
                sampler_entry(5, wgpu::SamplerBindingType::Comparison),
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
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&shadow_map.view) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&shadow_map.sampler) },
            ],
        });
        let mut renderer = Self {
            targets: FrameTargets::new(device, tier, 1, 1),
            area,
            frame,
            frame_bind_group,
            ground: Ground::new(device, &frame_layout),
            shadow_map,
            spheres: SphereImpostors::new(device, &frame_layout),
            cylinders: BondCylinders::new(device, &frame_layout),
            outline_hulls: OutlineHulls::new(device, &frame_layout),
            symmetry: SymmetryGuides::new(device, &frame_layout),
            label_glyphs: LabelGlyphs::new(device, &gpu.queue, &frame_layout),
            uploaded_revision: None,
            depth_resolve: DepthResolve::new(device),
            occlusion: AmbientOcclusion::new(device, &lookup.blue_noise, &linear_sampler, &nearest_sampler),
            depth_of_field: DepthOfField::new(device, &linear_sampler),
            focus_active: false,
            effects: EffectPasses::new(&frame_layout, &linear_sampler),
            bloom: Bloom::new(device, &linear_sampler),
            smaa: Smaa::new(device, &lookup.smaa_area, &lookup.smaa_search, &linear_sampler, &nearest_sampler),
            output_pass: OutputPass::new(device, FrameTargets::CANVAS_FORMAT),
            canvas_pass: CanvasPass::new(device, output_format, &linear_sampler),
            timer: None,
        };

        renderer.rebuild(gpu, area, resolution_scale, tier);

        renderer
    }

    pub fn fit(&mut self, gpu: &GpuContext, area: BenchArea, resolution_scale: f64, tier: QualityTier) {
        if area.surface_width == 0 || area.surface_height == 0 {
            return;
        }

        let (render_width, render_height) = Self::render_size(area.width(), area.height(), resolution_scale);
        let unchanged =
            self.targets.tier == tier && self.targets.width == render_width && self.targets.height == render_height;

        self.area = area;

        if !unchanged {
            self.rebuild(gpu, area, resolution_scale, tier);
        }
    }

    pub fn area(&self) -> BenchArea {
        self.area
    }

    pub fn time_gpu(&mut self, gpu: &GpuContext) {
        if self.timer.is_none() {
            self.timer = GpuTimer::new(&gpu.device, &gpu.queue);
        }
    }

    pub fn gpu_milliseconds(&self) -> Option<f64> {
        self.timer.as_ref().and_then(GpuTimer::last_milliseconds)
    }

    pub fn run_effects(&mut self, gpu: &GpuContext, scene: &mut BenchScene) -> bool {
        let Some(sources) = self.effects.run(&gpu.device, &gpu.queue, scene.take_effect_work()) else {
            return false;
        };

        scene.glow_from_gas(&sources);

        true
    }

    pub fn awaiting_effects(&self) -> bool {
        self.effects.awaiting_glow()
    }

    pub fn create_effects(&mut self, gpu: &GpuContext) {
        self.effects.create_gas_and_sparks(&gpu.device, &gpu.queue);
    }

    pub fn draw(
        &mut self,
        gpu: &GpuContext,
        surface: &SceneSurface,
        look: &Look,
        camera: &BenchCamera,
        scene: &BenchScene,
        overlay: &mut impl FrameOverlay,
    ) -> FrameOutcome {
        if let Some(timer) = &mut self.timer {
            timer.collect(&gpu.device);
        }

        self.prepare(gpu, look, camera, scene);

        let readback = self.timer.as_ref().and_then(GpuTimer::free_readback);
        let recorded = Cell::new(false);
        let overlay = Cell::new(Some(overlay));
        let outcome = surface.present(
            gpu,
            |encoder, view| {
                self.record(encoder, view, scene.detail(), readback);

                if let Some(overlay_now) = overlay.take() {
                    overlay_now.draw(encoder, view, &self.targets.canvas);
                    overlay.set(Some(overlay_now));
                }

                recorded.set(true);
            },
            || {
                if let Some(overlay_now) = overlay.take() {
                    overlay_now.before_present();
                }
            },
        );

        if let (Some(timer), Some(readback), true) = (&mut self.timer, readback, recorded.get()) {
            timer.map(readback);
        }

        outcome
    }

    fn prepare(&mut self, gpu: &GpuContext, look: &Look, camera: &BenchCamera, scene: &BenchScene) {
        let (device, queue) = (&gpu.device, &gpu.queue);
        let tier = self.targets.tier;
        let layout = scene.layout();
        let scene_camera = camera.scene_camera();
        let shadow_extent = ShadowMap::extent_for(&scene.bounds());
        let mut frame = BenchFrame::new(
            &scene_camera,
            look,
            camera.stage_scale(),
            tier == QualityTier::Low,
            shadow_extent,
            (self.targets.width, self.targets.height),
        );

        frame.expose(scene.exposure(look));
        frame.light_reactions(scene.reaction_lights());

        if self.uploaded_revision != Some(scene.layout_revision()) {
            let pieces: Vec<BondPiece> =
                layout.shown_bonds().flat_map(|bond| BondPiece::drawn_of(bond, &layout.atoms)).collect();

            self.spheres.write(device, queue, layout, &pieces);
            self.cylinders.write(device, queue, layout, &pieces);
            self.uploaded_revision = Some(scene.layout_revision());
        }

        self.shadow_map.update(
            device,
            queue,
            ShadowCasterState {
                layout_revision: scene.layout_revision(),
                detail: scene.detail(),
                extent: shadow_extent,
            },
            &self.spheres,
            &self.cylinders,
        );
        self.outline_hulls.write(device, queue, &scene.outline(camera), look.accent);
        self.symmetry.write(device, queue, scene.symmetry_guides(), scene.symmetry_revision(), look.accent);
        self.label_glyphs.write(device, queue, &scene.label_placements(camera, &look.label_ink), &scene_camera);
        queue.write_buffer(&self.frame, 0, bytemuck::bytes_of(&frame));
        self.ground.set_color(queue, look.ground);
        self.canvas_pass.write_settings(queue, self.area, look.background);
        self.effects.prepare(
            device,
            queue,
            &scene_camera,
            (self.targets.width, self.targets.height),
            f64::from(self.targets.width) / camera.viewport_width(),
        );

        let focus = scene.lens_focus().filter(|_| tier != QualityTier::Low);

        self.focus_active = focus.is_some();

        if let Some(focus) = &focus {
            self.depth_of_field.write_settings(queue, scene_camera.projection().inverse().as_mat4(), focus);
        }

        if tier != QualityTier::Low {
            let projection = scene_camera.webgl_projection();
            let occlusion = look.occlusion;

            self.output_pass.write_settings(
                queue,
                self.targets.width,
                self.targets.height,
                scene.exposure(look),
                look.vignette + focus.map_or(0.0, |focus| focus.vignette_deepening),
            );
            self.occlusion.write_settings(
                queue,
                &OcclusionView {
                    projection: projection.as_mat4(),
                    projection_inverse: projection.inverse().as_mat4(),
                    color: Vec4::new(occlusion.r as f32, occlusion.g as f32, occlusion.b as f32, 1.0),
                    fog_near: (look.fog.near * camera.stage_scale()) as f32,
                    fog_far: (look.fog.far * camera.stage_scale()) as f32,
                },
            );
        }
    }

    fn render_size(width: u32, height: u32, resolution_scale: f64) -> (u32, u32) {
        let scaled = |size: u32| ((f64::from(size) * resolution_scale).round() as u32).max(1);

        (scaled(width), scaled(height))
    }

    fn rebuild(&mut self, gpu: &GpuContext, area: BenchArea, resolution_scale: f64, tier: QualityTier) {
        let device = &gpu.device;
        let (render_width, render_height) = Self::render_size(area.width(), area.height(), resolution_scale);

        self.area = area;
        self.targets = FrameTargets::new(device, tier, render_width, render_height);

        let targets = &self.targets;

        if tier == QualityTier::Low {
            self.depth_resolve.release();
            self.occlusion.release();
            self.depth_of_field.release();
            self.output_pass.release();
        } else {
            self.depth_of_field.fit(device, &targets.occluded, &targets.depth, render_width, render_height);
            self.depth_resolve.fit(device, &targets.scene_depth, tier == QualityTier::High);
            self.occlusion.fit(
                device,
                targets.resolved_scene(),
                &targets.depth,
                render_width,
                render_height,
                tier == QualityTier::Medium,
            );
            self.output_pass.bind_scene(device, &targets.processed);
        }

        if tier == QualityTier::High {
            self.bloom.fit(device, &targets.occluded, render_width, render_height);
        } else {
            self.bloom.release();
        }

        if tier == QualityTier::Medium {
            self.smaa.fit(device, &targets.occluded, render_width, render_height);
        } else {
            self.smaa.release();
        }

        self.canvas_pass.bind_canvas(device, &targets.canvas);
        self.effects.fit(
            device,
            &gpu.queue,
            (tier != QualityTier::Low).then_some((&targets.depth, render_width, render_height)),
        );
    }

    fn record(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        detail: LevelOfDetail,
        readback: Option<usize>,
    ) {
        let targets = &self.targets;
        let tier = targets.tier;
        let timer = self.timer.as_ref().filter(|_| readback.is_some());

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bench"),
                color_attachments: &[Some(targets.color_attachment())],
                depth_stencil_attachment: Some(targets.depth_attachment()),
                timestamp_writes: timer.map(GpuTimer::first_pass),
                ..Default::default()
            });

            self.ground.draw(&mut pass, &self.frame_bind_group, tier);
            self.spheres.draw(&mut pass, &self.frame_bind_group, tier);
            self.cylinders.draw(&mut pass, &self.frame_bind_group, tier, detail);
            self.symmetry.draw_opaque(&mut pass, &self.frame_bind_group, tier);
            self.outline_hulls.draw(&mut pass, &self.frame_bind_group, tier);
            self.symmetry.draw_translucent(&mut pass, &self.frame_bind_group, tier);
            self.label_glyphs.draw(&mut pass, &self.frame_bind_group, tier);
            self.effects.draw_sparks(&mut pass, &self.frame_bind_group, tier);
        }

        match tier {
            QualityTier::High => {
                self.depth_resolve.draw(encoder, &targets.depth);
                self.occlusion.draw(encoder, &targets.occluded);
                self.focus(encoder);
                self.effects.draw_gas(encoder, &targets.occluded);
                self.bloom.draw(encoder, &targets.processed);
                self.output_pass.draw(encoder, &targets.canvas);
            }
            QualityTier::Medium => {
                self.depth_resolve.draw(encoder, &targets.depth);
                self.occlusion.draw(encoder, &targets.occluded);
                self.focus(encoder);
                self.effects.draw_gas(encoder, &targets.occluded);
                self.smaa.draw(encoder, &targets.processed);
                self.output_pass.draw(encoder, &targets.canvas);
            }
            QualityTier::Low => {}
        }

        self.canvas_pass.draw(encoder, output, timer.map(GpuTimer::last_pass));

        if let (Some(timer), Some(readback)) = (timer, readback) {
            timer.resolve(encoder, readback);
        }
    }

    fn focus(&self, encoder: &mut wgpu::CommandEncoder) {
        if self.focus_active {
            self.depth_of_field.draw(encoder, &self.targets.occluded_texture);
        }
    }
}
