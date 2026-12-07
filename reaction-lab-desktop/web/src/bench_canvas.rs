use std::collections::HashMap;
use std::fmt::Display;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use reaction_lab_render::glam::DVec2;
use reaction_lab_render::wgpu;
use reaction_lab_render::{
    BenchArea, BenchCamera, BenchRenderer, BenchScene, FrameOutcome, GpuContext, LayoutUnit, Look, MouseButton,
    QualityGovernor, QualityLevel, ReactionScript, SceneSurface, UnitAnchor,
};
use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::ambient_description::AmbientDescription;
use crate::empty_overlay::EmptyOverlay;
use crate::picked_atom::PickedAtom;
use crate::picked_bond::PickedBond;
use crate::reaction_script_description::ReactionScriptDescription;
use crate::symmetry_guides_description::SymmetryGuidesDescription;
use crate::unit_description::UnitDescription;

#[wasm_bindgen]
pub struct BenchCanvas {
    gpu: GpuContext,
    surface: SceneSurface,
    renderer: BenchRenderer,
    camera: BenchCamera,
    scene: BenchScene,
    governor: QualityGovernor,
    look: Look,
    lost: Arc<AtomicBool>,
    last_script: Option<(String, Arc<ReactionScript>)>,
}

#[wasm_bindgen]
impl BenchCanvas {
    pub async fn open(
        canvas: HtmlCanvasElement,
        surface_width: u32,
        surface_height: u32,
    ) -> Result<BenchCanvas, JsError> {
        std::panic::set_hook(Box::new(|panic| Self::report(panic)));

        let (gpu, surface) = Self::connect(canvas).await?;
        let validation = gpu.device().push_error_scope(wgpu::ErrorFilter::Validation);
        let out_of_memory = gpu.device().push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let internal = gpu.device().push_error_scope(wgpu::ErrorFilter::Internal);
        let built = Self::build(gpu, surface, surface_width, surface_height);
        let internal = internal.pop();
        let out_of_memory = out_of_memory.pop();
        let validation = validation.pop();
        let error = internal.await.or(out_of_memory.await).or(validation.await);
        let bench = built?;

        match error {
            Some(error) => Err(Self::failure(error)),
            None => Ok(bench),
        }
    }

    pub fn adopt(&mut self, previous: &mut BenchCanvas) {
        let viewport = BenchCamera::new(1.0, 1.0);

        self.scene = std::mem::take(&mut previous.scene);
        self.camera = std::mem::replace(&mut previous.camera, viewport);
        self.governor = std::mem::take(&mut previous.governor);
        self.look = std::mem::replace(&mut previous.look, Look::light());
        self.last_script = previous.last_script.take();

        let level = self.governor.level();

        self.renderer.fit(&self.gpu, self.renderer.area(), 1.0, level.tier);
        self.scene.set_effects_quality(&level);
    }

    pub fn reset(&mut self) {
        self.scene.end_run();
        self.renderer.run_effects(&self.gpu, &mut self.scene);
        self.scene = BenchScene::default();
        self.camera = BenchCamera::new(1.0, 1.0);
        self.governor = QualityGovernor::default();
        self.look = Look::light();
        self.last_script = None;

        let level = self.governor.level();

        self.renderer.fit(&self.gpu, self.renderer.area(), 1.0, level.tier);
        self.scene.set_effects_quality(&level);
    }

    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    pub fn resize(&mut self, surface_width: u32, surface_height: u32, viewport_width: f64, viewport_height: f64) {
        if surface_width == 0 || surface_height == 0 {
            return;
        }

        self.surface.resize(&self.gpu, surface_width, surface_height);
        self.renderer.fit(&self.gpu, BenchArea::whole(surface_width, surface_height), 1.0, self.governor.level().tier);
        self.scene.resize(viewport_width, viewport_height, &mut self.camera);
    }

    pub fn set_dark(&mut self, dark: bool) {
        self.look = if dark { Look::dark() } else { Look::light() };
    }

    pub fn set_reduced_motion(&mut self, reduced: bool) {
        self.scene.set_reduced_motion(reduced);
    }

    pub fn set_units(&mut self, units: &str, animated: bool) -> Result<(), JsError> {
        let units: Vec<LayoutUnit> = Self::parse::<Vec<UnitDescription>>(units)?.into_iter().map(Into::into).collect();

        self.scene.set_units(&units, &mut self.camera, animated);

        Ok(())
    }

    pub fn set_highlight(&mut self, level_by_unit_id: &str) -> Result<(), JsError> {
        self.scene.set_highlight(Self::parse::<HashMap<String, f64>>(level_by_unit_id)?);

        Ok(())
    }

    pub fn set_ambient(&mut self, ambient: &str) -> Result<(), JsError> {
        self.scene.set_ambient(Self::parse::<AmbientDescription>(ambient)?.into());

        Ok(())
    }

    pub fn set_symmetry_guides(&mut self, guides: Option<String>) -> Result<(), JsError> {
        let guides = match guides {
            Some(guides) => Some(Self::parse::<SymmetryGuidesDescription>(&guides)?.into()),
            None => None,
        };

        self.scene.set_symmetry_guides(guides);

        Ok(())
    }

    pub fn cover_bench(&mut self, covered_pixels: f64, animated: bool) {
        self.scene.cover_bench(covered_pixels, animated, &mut self.camera);
    }

    pub fn frame(&mut self, animated: bool) {
        self.scene.frame(&mut self.camera, animated);
    }

    pub fn focus_unit(&mut self, unit_id: &str, animated: bool) -> bool {
        self.scene.focus_unit(unit_id, &mut self.camera, animated)
    }

    pub fn pick(&self, x: f64, y: f64) -> Option<String> {
        let cursor = DVec2::new(x, y);
        let unit = self.scene.pick(&self.camera, cursor)?;
        let atom = self.scene.pick_atom(&self.camera, cursor)?;

        serde_json::to_string(&PickedAtom {
            unit_id: unit.id.clone(),
            substance_id: unit.substance_id.clone(),
            atom_index: atom.atom_index,
        })
        .ok()
    }

    pub fn pick_bond(&self, x: f64, y: f64, reach: f64) -> Option<String> {
        let bond = self.scene.pick_bond(&self.camera, DVec2::new(x, y), reach)?;

        serde_json::to_string(&PickedBond {
            unit_id: bond.unit_id,
            from_index: bond.from_index,
            to_index: bond.to_index,
        })
        .ok()
    }

    pub fn anchor_for(&self, unit_id: &str) -> Option<Box<[f64]>> {
        self.scene.anchor_for(unit_id, &self.camera).map(Self::anchor_values)
    }

    pub fn atom_anchor(&self, unit_id: &str, atom_index: usize) -> Option<Box<[f64]>> {
        self.scene.atom_anchor(unit_id, atom_index, &self.camera).map(Self::anchor_values)
    }

    pub fn bond_anchor(&self, unit_id: &str, from_index: usize, to_index: usize, radius: f64) -> Option<Box<[f64]>> {
        self.scene.bond_anchor(unit_id, (from_index, to_index), radius, &self.camera).map(Self::anchor_values)
    }

    pub fn begin_run(&mut self, script: &str, animated: bool) -> Result<(), JsError> {
        let script = match &self.last_script {
            Some((last_json, last_script)) if last_json == script => Arc::clone(last_script),
            _ => {
                let parsed = Arc::new(ReactionScript::from(Self::parse::<ReactionScriptDescription>(script)?));

                self.last_script = Some((script.to_owned(), Arc::clone(&parsed)));

                parsed
            }
        };

        self.scene.begin_run(script, &mut self.camera, animated);

        Ok(())
    }

    pub fn pause_run(&mut self) {
        self.scene.director_mut().pause();
    }

    pub fn resume_run(&mut self) {
        self.scene.director_mut().resume();
    }

    pub fn seek_run(&mut self, seconds: f64) {
        self.scene.director_mut().seek(seconds);
    }

    pub fn end_run(&mut self) {
        self.scene.end_run();
    }

    pub fn run_seconds(&self) -> f64 {
        self.scene.director().elapsed_seconds()
    }

    pub fn take_finished(&mut self) -> bool {
        self.scene.director_mut().take_finished()
    }

    pub fn press(&mut self, button: u32, x: f64, y: f64) {
        if let Some(button) = Self::mouse_button(button) {
            self.camera.press(button, DVec2::new(x, y));
        }
    }

    pub fn release(&mut self, button: u32, x: f64, y: f64) {
        if let Some(button) = Self::mouse_button(button) {
            self.camera.release(button, DVec2::new(x, y));
        }
    }

    pub fn move_pointer(&mut self, x: f64, y: f64) {
        self.camera.move_cursor(DVec2::new(x, y));
    }

    pub fn scroll(&mut self, scroll_pixels: f64, zooms_lens: bool, x: f64, y: f64) {
        self.camera.scroll(scroll_pixels, zooms_lens, DVec2::new(x, y));
    }

    pub fn touch_down(&mut self, finger: u32, x: f64, y: f64) {
        self.camera.touch_down(u64::from(finger), DVec2::new(x, y));
    }

    pub fn touch_move(&mut self, finger: u32, x: f64, y: f64) {
        self.camera.touch_move(u64::from(finger), DVec2::new(x, y));
    }

    pub fn touch_up(&mut self, finger: u32) {
        self.camera.touch_up(u64::from(finger));
    }

    pub fn cancel_input(&mut self) {
        self.camera.cancel();
    }

    pub fn dragging(&self) -> bool {
        self.camera.is_dragging()
    }

    pub fn step(&mut self, step_seconds: f64) {
        self.scene.step(step_seconds);
    }

    pub fn update(&mut self, delta_seconds: f64, step_remainder_seconds: f64) -> bool {
        let update = self.scene.update(delta_seconds, step_remainder_seconds, &mut self.camera);
        let glow_arrived = self.renderer.run_effects(&self.gpu, &mut self.scene);

        update.present || glow_arrived
    }

    pub fn draw(&mut self) -> bool {
        let outcome =
            self.renderer.draw(&self.gpu, &self.surface, &self.look, &self.camera, &self.scene, &mut EmptyOverlay);

        outcome == FrameOutcome::Presented
    }

    pub fn govern(&mut self, interval_seconds: f64) -> bool {
        let Some(level) = self.governor.sample(interval_seconds) else {
            return false;
        };

        self.apply_level(&level);

        true
    }

    pub fn quality_name(&self) -> String {
        self.governor.level().name.to_string()
    }

    pub fn resolution_scale(&self) -> f64 {
        self.governor.level().resolution_scale
    }

    pub fn last_interval_seconds(&self) -> f64 {
        self.governor.last_interval_seconds()
    }

    pub fn time_gpu(&mut self) {
        self.renderer.time_gpu(&self.gpu);
    }

    pub fn gpu_milliseconds(&self) -> Option<f64> {
        self.renderer.gpu_milliseconds()
    }
}

impl Drop for BenchCanvas {
    fn drop(&mut self) {
        self.gpu.device().destroy();
    }
}

impl BenchCanvas {
    async fn connect(canvas: HtmlCanvasElement) -> Result<(GpuContext, wgpu::Surface<'static>), JsError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(Self::failure)?;
        let gpu = GpuContext::new(instance, Some(&surface)).await.map_err(Self::failure)?;

        gpu.device().on_uncaptured_error(Arc::new(|error| Self::report(&error)));

        Ok((gpu, surface))
    }

    fn build(
        gpu: GpuContext,
        surface: wgpu::Surface<'static>,
        surface_width: u32,
        surface_height: u32,
    ) -> Result<BenchCanvas, JsError> {
        let surface = SceneSurface::new(surface, &gpu, surface_width, surface_height).map_err(Self::failure)?;
        let governor = QualityGovernor::default();
        let level = governor.level();
        let area = BenchArea::whole(surface_width, surface_height);
        let mut renderer = BenchRenderer::new(&gpu, area, 1.0, level.tier, surface.format());
        let mut scene = BenchScene::default();

        renderer.create_effects(&gpu);
        scene.set_effects_quality(&level);

        let mut bench = Self {
            lost: Self::watch_loss(&gpu),
            gpu,
            surface,
            renderer,
            camera: BenchCamera::new(1.0, 1.0),
            scene,
            governor,
            look: Look::light(),
            last_script: None,
        };

        bench.draw();

        Ok(bench)
    }

    fn watch_loss(gpu: &GpuContext) -> Arc<AtomicBool> {
        let lost = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&lost);

        gpu.device().set_device_lost_callback(move |reason, _| {
            if reason != wgpu::DeviceLostReason::Destroyed {
                flag.store(true, Ordering::Relaxed);
            }
        });

        lost
    }

    fn apply_level(&mut self, level: &QualityLevel) {
        self.scene.set_detail_ceiling(level.detail_ceiling, &self.camera);
        self.scene.set_effects_quality(level);
        self.renderer.fit(&self.gpu, self.renderer.area(), 1.0, level.tier);
    }

    fn anchor_values(anchor: UnitAnchor) -> Box<[f64]> {
        Box::new([
            anchor.center_x,
            anchor.center_y,
            anchor.radius_pixels,
            anchor.viewport_width,
            anchor.viewport_height,
            if anchor.on_screen { 1.0 } else { 0.0 },
        ])
    }

    fn mouse_button(button: u32) -> Option<MouseButton> {
        match button {
            0 => Some(MouseButton::Left),
            1 => Some(MouseButton::Middle),
            2 => Some(MouseButton::Right),
            _ => None,
        }
    }

    fn parse<Described: DeserializeOwned>(json: &str) -> Result<Described, JsError> {
        serde_json::from_str(json).map_err(Self::failure)
    }

    fn report(problem: &dyn Display) {
        web_sys::console::error_1(&problem.to_string().into());
    }

    fn failure(error: impl Display) -> JsError {
        JsError::new(&error.to_string())
    }
}
