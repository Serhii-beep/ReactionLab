use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use glam::{DVec2, DVec3};

use crate::atom_labels::AtomLabels;
use crate::bench_ambient::BenchAmbient;
use crate::bench_bounds::BenchBounds;
use crate::bench_layout::BenchLayout;
use crate::dynamics_recording::DynamicsRecording;
use crate::effect_work::EffectWork;
use crate::glow_source::GlowSource;
use crate::highlight_fade::HighlightFade;
use crate::incandescence::Incandescence;
use crate::label_ink::LabelInk;
use crate::label_placement::LabelPlacement;
use crate::lens_focus::LensFocus;
use crate::lens_shift::LensShift;
use crate::matter::ROOM_TEMPERATURE_KELVIN;
use crate::orbit_controls::OrbitControls;
use crate::outlined_bond::OutlinedBond;
use crate::ray_segment::RaySegment;
use crate::reaction_effects::ReactionEffects;
use crate::reaction_light::ReactionLight;
use crate::reaction_lights::ReactionLights;
use crate::reaction_motion::ReactionMotion;
use crate::run_camera::RunCamera;
use crate::screen_projection::{projected_radius, world_per_pixel};
use crate::selection_outline::SelectionOutline;
use crate::shown_bench::ShownBench;
use crate::{
    AtomPick, BenchCamera, BondPick, DirectorStatus, LayoutUnit, LevelOfDetail, Look, PlacedUnit, QualityLevel,
    ReactionDirector, ReactionScript, SceneUpdate, SymmetryGuideSet, UnitAnchor,
};

static LAYOUT_REVISIONS: AtomicU64 = AtomicU64::new(1);

pub struct BenchScene {
    layout: BenchLayout,
    ambient: BenchAmbient,
    motion: Option<ReactionMotion>,
    director: ReactionDirector,
    recording_cache: Option<(Arc<ReactionScript>, Arc<DynamicsRecording>)>,
    run_camera: RunCamera,
    lens_shift: LensShift,
    lens_focus: Option<LensFocus>,
    labels: AtomLabels,
    labels_shown: ShownBench,
    outlined_bonds: Vec<OutlinedBond>,
    highlight: HighlightFade,
    reaction_lights: ReactionLights,
    effects: ReactionEffects,
    effects_busy: bool,
    glow_exposure_scale: f64,
    detail: LevelOfDetail,
    detail_ceiling: LevelOfDetail,
    camera_was_moving: bool,
    layout_revision: u64,
    symmetry_guides: Option<SymmetryGuideSet>,
    symmetry_revision: u64,
    needs_render: bool,
}

impl Default for BenchScene {
    fn default() -> Self {
        let layout = BenchLayout::empty();

        Self {
            labels: AtomLabels::of(&layout),
            labels_shown: ShownBench::Bench,
            outlined_bonds: Vec::new(),
            layout,
            ambient: BenchAmbient::room(),
            motion: None,
            director: ReactionDirector::default(),
            recording_cache: None,
            run_camera: RunCamera::default(),
            lens_shift: LensShift::default(),
            lens_focus: None,
            highlight: HighlightFade::new(),
            reaction_lights: ReactionLights::default(),
            effects: ReactionEffects::default(),
            effects_busy: false,
            glow_exposure_scale: 1.0,
            detail: LevelOfDetail::High,
            detail_ceiling: LevelOfDetail::High,
            camera_was_moving: false,
            layout_revision: LAYOUT_REVISIONS.fetch_add(1, Ordering::Relaxed),
            symmetry_guides: None,
            symmetry_revision: 0,
            needs_render: true,
        }
    }
}

impl BenchScene {
    const FOCUS_MARGIN: f64 = 2.4;
    const OUTLINE_PIXELS: f64 = 2.5;
    const ANCHOR_MARGIN: f64 = 1.5;

    pub fn set_units(&mut self, units: &[LayoutUnit], camera: &mut BenchCamera, animated: bool) {
        self.motion = None;
        self.layout = BenchLayout::of(units, ROOM_TEMPERATURE_KELVIN);
        self.fit_bench(camera, animated);
        self.show();
    }

    pub fn set_ambient(&mut self, ambient: BenchAmbient) {
        if ambient == self.ambient {
            return;
        }

        self.ambient = ambient;

        if self.motion.is_none() {
            self.show();
        }
    }

    pub fn begin_run(&mut self, script: Arc<ReactionScript>, camera: &mut BenchCamera, animated: bool) {
        let cached = self
            .recording_cache
            .as_ref()
            .filter(|(cached_script, _)| Arc::ptr_eq(cached_script, &script))
            .map(|(_, recording)| recording.clone());
        let mut motion = ReactionMotion::new(script.clone(), cached);

        motion.frame_at(0.0);
        self.recording_cache = Some((script.clone(), motion.recording.clone()));
        self.effects.begin(&motion.trace, motion.gas_run.clone());
        self.director.start(script.clone());
        self.run_camera.end();
        self.lens_focus = None;

        if animated {
            let distance_per_framed_radius = camera.distance_per_framed_radius(self.lens_shift.shown_height_share());

            self.run_camera.begin(&script, &motion.camera_cues, camera, distance_per_framed_radius);
        }

        self.motion = Some(motion);
        self.fit_bench(camera, animated);
        self.show();
    }

    pub fn end_run(&mut self) {
        self.effects.end();
        self.effects_busy = false;
        self.director.stop();
        self.run_camera.end();
        self.lens_focus = None;

        if let Some(motion) = self.motion.take() {
            self.layout = motion.shown().clone();
            self.labels_shown = ShownBench::Bench;
            self.show();
        }
    }

    pub fn set_effects_quality(&mut self, level: &QualityLevel) {
        self.effects.set_quality(level);
    }

    pub fn director(&self) -> &ReactionDirector {
        &self.director
    }

    pub fn director_mut(&mut self) -> &mut ReactionDirector {
        &mut self.director
    }

    pub fn step(&mut self, step_seconds: f64) {
        self.director.advance(step_seconds);
    }

    pub fn frame(&mut self, camera: &mut BenchCamera, animated: bool) {
        self.frame_bench(camera, animated);
    }

    pub fn cover_bench(&mut self, covered_pixels: f64, animated: bool, camera: &mut BenchCamera) {
        self.lens_shift.cover(covered_pixels, animated);
        self.apply_lens(camera);
    }

    pub fn resize(&mut self, viewport_width: f64, viewport_height: f64, camera: &mut BenchCamera) {
        self.lens_shift.set_viewport_size(viewport_width, viewport_height);
        camera.set_lens(self.lens_shift.shift_pixels(), self.lens_shift.target_height_share());
        camera.resize(viewport_width, viewport_height);
        self.apply_lens(camera);
    }

    pub fn focus_unit(&self, unit_id: &str, camera: &mut BenchCamera, animated: bool) -> bool {
        let Some(unit) = self.placed_unit(unit_id) else {
            return false;
        };

        camera.focus(unit.center, unit.radius, Self::FOCUS_MARGIN, animated);

        true
    }

    pub fn set_highlight(&mut self, target_level_by_unit_id: HashMap<String, f64>) {
        self.highlight.set_target_levels(target_level_by_unit_id);
    }

    pub fn set_reduced_motion(&mut self, enabled: bool) {
        self.highlight.set_reduced_motion(enabled);
    }

    pub fn set_detail_ceiling(&mut self, ceiling: LevelOfDetail, camera: &BenchCamera) -> bool {
        self.detail_ceiling = ceiling;

        self.refresh_detail(camera)
    }

    pub fn pick(&self, camera: &BenchCamera, cursor: DVec2) -> Option<&PlacedUnit> {
        let (width, height) = (camera.viewport_width(), camera.viewport_height());

        if width == 0.0 || height == 0.0 {
            return None;
        }

        let shown = self.layout();
        let scene_camera = camera.scene_camera();
        let origin = scene_camera.position();
        let direction =
            scene_camera.ray_direction(DVec2::new((cursor.x / width) * 2.0 - 1.0, -(cursor.y / height) * 2.0 + 1.0));
        let mut nearest = None;
        let mut best = f64::INFINITY;

        for atom in &shown.atoms {
            if let Some(distance) = Self::hit_distance_squared(origin, direction, atom.position, atom.radius)
                && distance < best
            {
                best = distance;
                nearest = Some(atom.unit_index);
            }
        }

        nearest.map(|unit| &shown.units[unit])
    }

    pub fn pick_atom(&self, camera: &BenchCamera, cursor: DVec2) -> Option<AtomPick> {
        let (origin, direction) = self.pick_ray(camera, cursor)?;
        let shown = self.layout();
        let mut nearest = None;
        let mut best = f64::INFINITY;

        for (index, atom) in shown.atoms.iter().enumerate() {
            if let Some(distance) = Self::hit_distance_squared(origin, direction, atom.position, atom.radius)
                && distance < best
            {
                best = distance;
                nearest = Some(index);
            }
        }

        let index = nearest?;
        let unit_index = shown.atoms[index].unit_index;
        let first = shown.atoms.iter().position(|atom| atom.unit_index == unit_index)?;

        Some(AtomPick { unit_id: shown.units.get(unit_index)?.id.clone(), atom_index: index - first })
    }

    pub fn pick_bond(&self, camera: &BenchCamera, cursor: DVec2, reach: f64) -> Option<BondPick> {
        let (origin, direction) = self.pick_ray(camera, cursor)?;
        let layout = &self.layout;
        let mut nearest = None;
        let mut best = f64::INFINITY;

        for bond in &layout.bonds {
            let (Some(from), Some(to)) = (layout.atoms.get(bond.from), layout.atoms.get(bond.to)) else {
                continue;
            };
            let (squared, on_ray) = RaySegment::distance_squared(origin, direction, from.position, to.position);

            if squared <= reach * reach {
                let distance = on_ray.distance_squared(origin);

                if distance < best {
                    best = distance;
                    nearest = Some(bond);
                }
            }
        }

        let bond = nearest?;
        let unit_index = layout.atoms[bond.from].unit_index;
        let first = layout.atoms.iter().position(|atom| atom.unit_index == unit_index)?;

        Some(BondPick {
            unit_id: layout.units.get(unit_index)?.id.clone(),
            from_index: bond.from - first,
            to_index: bond.to - first,
        })
    }

    pub fn atom_anchor(&self, unit_id: &str, atom_index: usize, camera: &BenchCamera) -> Option<UnitAnchor> {
        let atom = self.unit_atom(unit_id, atom_index)?;

        Some(Self::anchor_at(atom.position, atom.radius, camera))
    }

    pub fn bond_anchor(
        &self,
        unit_id: &str,
        (from_index, to_index): (usize, usize),
        radius: f64,
        camera: &BenchCamera,
    ) -> Option<UnitAnchor> {
        let from = self.unit_atom(unit_id, from_index)?.position;
        let to = self.unit_atom(unit_id, to_index)?.position;

        Some(Self::anchor_at(from.lerp(to, 0.5), radius, camera))
    }

    pub fn atom_position(&self, unit_id: &str, atom_index: usize) -> Option<DVec3> {
        self.unit_atom(unit_id, atom_index).map(|atom| atom.position)
    }

    pub fn set_symmetry_guides(&mut self, guides: Option<SymmetryGuideSet>) {
        if guides != self.symmetry_guides {
            self.symmetry_guides = guides;
            self.symmetry_revision = LAYOUT_REVISIONS.fetch_add(1, Ordering::Relaxed);
            self.needs_render = true;
        }
    }

    pub(crate) fn symmetry_guides(&self) -> Option<&SymmetryGuideSet> {
        self.symmetry_guides.as_ref()
    }

    pub(crate) fn symmetry_revision(&self) -> u64 {
        self.symmetry_revision
    }

    pub fn anchor_for(&self, unit_id: &str, camera: &BenchCamera) -> Option<UnitAnchor> {
        let unit = self.placed_unit(unit_id)?;
        let scene_camera = camera.scene_camera();
        let clip = scene_camera.webgl_projection() * scene_camera.view() * unit.center.extend(1.0);
        let ndc = clip.truncate() / clip.w;
        let (width, height) = (camera.viewport_width(), camera.viewport_height());

        Some(UnitAnchor {
            center_x: ((ndc.x + 1.0) / 2.0) * width,
            center_y: ((1.0 - ndc.y) / 2.0) * height,
            radius_pixels: projected_radius(
                unit.radius,
                scene_camera.position().distance(unit.center),
                OrbitControls::FIELD_OF_VIEW_DEGREES,
                height,
            ),
            viewport_width: width,
            viewport_height: height,
            on_screen: ndc.z < 1.0 && ndc.x.abs() <= Self::ANCHOR_MARGIN && ndc.y.abs() <= Self::ANCHOR_MARGIN,
        })
    }

    pub fn update(&mut self, delta_seconds: f64, step_remainder_seconds: f64, camera: &mut BenchCamera) -> SceneUpdate {
        let resized = self.lens_shift.set_viewport_size(camera.viewport_width(), camera.viewport_height());
        let shifting = self.lens_shift.update(delta_seconds);

        if resized || shifting {
            self.apply_lens(camera);
        }

        self.advance_run(step_remainder_seconds, camera);

        let mut camera_moved = camera.update(delta_seconds);

        if camera.take_took_over() && self.run_camera.directing() {
            if camera.pressed_in_place() {
                self.follow_run(self.run_camera.followed_seconds(), camera);
                camera_moved = camera.update(0.0) || camera_moved;
            } else {
                self.run_camera.end();
                self.lens_focus = None;
            }
        }
        let fading = self.highlight.update(delta_seconds);
        let settled = self.camera_was_moving && !camera_moved;

        self.camera_was_moving = camera_moved;

        let detail_changed = settled && self.refresh_detail(camera);
        let present = camera_moved || fading || shifting || detail_changed || std::mem::take(&mut self.needs_render);

        SceneUpdate {
            camera_moved,
            present,
            animating: camera_moved || fading || shifting || self.running() || self.effects_busy,
        }
    }

    pub(crate) fn layout(&self) -> &BenchLayout {
        self.motion.as_ref().map_or(&self.layout, ReactionMotion::shown)
    }

    pub(crate) fn bounds(&self) -> BenchBounds {
        self.motion.as_ref().map_or(self.layout.bounds, |motion| motion.bounds)
    }

    pub(crate) fn layout_revision(&self) -> u64 {
        self.layout_revision
    }

    pub(crate) fn detail(&self) -> LevelOfDetail {
        self.detail
    }

    pub(crate) fn exposure(&self, look: &Look) -> f64 {
        look.exposure * self.glow_exposure_scale
    }

    pub(crate) fn lens_focus(&self) -> Option<LensFocus> {
        self.lens_focus
    }

    pub(crate) fn reaction_lights(&self) -> &[ReactionLight] {
        self.reaction_lights.lights()
    }

    pub(crate) fn take_effect_work(&mut self) -> Vec<EffectWork> {
        self.effects.take_work()
    }

    pub(crate) fn glow_from_gas(&mut self, sources: &[GlowSource]) {
        self.reaction_lights.glow_from_gas(sources);
    }

    pub(crate) fn outline(&self, camera: &BenchCamera) -> SelectionOutline {
        let thickness = Self::OUTLINE_PIXELS
            * world_per_pixel(camera.distance(), OrbitControls::FIELD_OF_VIEW_DEGREES, camera.viewport_height());

        SelectionOutline::of(self.layout(), &self.outlined_bonds, self.highlight.level_by_unit_id(), thickness)
    }

    pub(crate) fn label_placements(&self, camera: &BenchCamera, ink: &LabelInk) -> Vec<LabelPlacement> {
        self.labels.placements(self.layout(), &camera.scene_camera(), camera.viewport_height(), ink)
    }

    fn running(&self) -> bool {
        self.motion.is_some() && self.director.status() == DirectorStatus::Playing
    }

    fn advance_run(&mut self, step_remainder_seconds: f64, camera: &mut BenchCamera) {
        let Some(motion) = &mut self.motion else {
            self.effects_busy = false;

            return;
        };

        if let Some(seconds) = self.director.take_shown_seconds(step_remainder_seconds) {
            motion.frame_at(seconds);
            self.show();
            self.follow_run(seconds, camera);
        }

        let elapsed_seconds = self.director.shown_seconds() + self.director.seconds_since_finish();

        if self.effects.set_elapsed(elapsed_seconds) {
            self.needs_render = true;
        }

        self.effects_busy = self.effects.steps_due(elapsed_seconds)
            || (self.director.status() == DirectorStatus::Finished && self.effects.shown());
    }

    fn follow_run(&mut self, seconds: f64, camera: &mut BenchCamera) {
        let distance_per_framed_radius = camera.distance_per_framed_radius(self.lens_shift.shown_height_share());

        if let Some(focus) = self.run_camera.follow(seconds, camera, distance_per_framed_radius) {
            self.lens_focus = Some(focus);
        }
    }

    fn apply_lens(&mut self, camera: &mut BenchCamera) {
        camera.set_lens(self.lens_shift.shift_pixels(), self.lens_shift.target_height_share());

        if self.run_camera.directing() {
            self.follow_run(self.run_camera.followed_seconds(), camera);
        }

        self.needs_render = true;
    }

    fn frame_bench(&mut self, camera: &mut BenchCamera, animated: bool) -> f64 {
        if self.run_camera.directing() && !animated {
            let distance = camera.fence_bench(self.bounds());

            self.follow_run(self.director.shown_seconds(), camera);

            return distance;
        }

        camera.frame_bench(self.bounds(), animated)
    }

    fn show(&mut self) {
        if self.motion.is_none() {
            self.settle_ambient();
        }

        let shown_bench = self.motion.as_ref().map_or(ShownBench::Bench, ReactionMotion::shown_bench);
        let shown = self.motion.as_ref().map_or(&self.layout, ReactionMotion::shown);
        let incandescence = Incandescence::get();
        let brightest = shown
            .atoms
            .iter()
            .fold(0.0, |most: f64, atom| most.max(incandescence.luminance_of(atom.temperature_kelvin, 1.0)));

        self.glow_exposure_scale =
            if brightest > Look::LIT_WHITE_LUMINANCE { Look::LIT_WHITE_LUMINANCE / brightest } else { 1.0 };
        self.reaction_lights.shine(&shown.atoms);
        self.outlined_bonds = OutlinedBond::all_of(shown);

        if shown_bench != self.labels_shown || shown_bench == ShownBench::Bench {
            self.labels = AtomLabels::of(shown);
            self.labels_shown = shown_bench;
        }

        self.layout_revision = LAYOUT_REVISIONS.fetch_add(1, Ordering::Relaxed);
        self.needs_render = true;
    }

    fn settle_ambient(&mut self) {
        let BenchLayout { atoms, units, .. } = &mut self.layout;

        for atom in atoms.iter_mut() {
            atom.temperature_kelvin = self.ambient.kelvin;

            if let Some(phase) =
                units.get(atom.unit_index).and_then(|unit| self.ambient.phase_by_substance_id.get(&unit.substance_id))
            {
                atom.phase = *phase;
            }
        }
    }

    fn fit_bench(&mut self, camera: &mut BenchCamera, animated: bool) {
        let distance = self.frame_bench(camera, animated && !self.run_camera.directing());

        self.detail = self.detail_for(self.detail_distance(distance, camera), camera);
    }

    fn detail_distance(&self, camera_distance: f64, camera: &BenchCamera) -> f64 {
        if self.run_camera.directing() {
            self.run_camera.nearest_distance(camera.distance_per_framed_radius(self.lens_shift.shown_height_share()))
        } else {
            camera_distance
        }
    }

    fn pick_ray(&self, camera: &BenchCamera, cursor: DVec2) -> Option<(DVec3, DVec3)> {
        let (width, height) = (camera.viewport_width(), camera.viewport_height());

        if width == 0.0 || height == 0.0 {
            return None;
        }

        let scene_camera = camera.scene_camera();

        Some((
            scene_camera.position(),
            scene_camera.ray_direction(DVec2::new((cursor.x / width) * 2.0 - 1.0, -(cursor.y / height) * 2.0 + 1.0)),
        ))
    }

    fn unit_atom(&self, unit_id: &str, atom_index: usize) -> Option<&crate::placed_atom::PlacedAtom> {
        let layout = &self.layout;
        let unit_index = layout.units.iter().position(|unit| unit.id == unit_id)?;
        let first = layout.atoms.iter().position(|atom| atom.unit_index == unit_index)?;

        layout.atoms.get(first + atom_index).filter(|atom| atom.unit_index == unit_index)
    }

    fn anchor_at(center: DVec3, radius: f64, camera: &BenchCamera) -> UnitAnchor {
        let scene_camera = camera.scene_camera();
        let clip = scene_camera.webgl_projection() * scene_camera.view() * center.extend(1.0);
        let ndc = clip.truncate() / clip.w;
        let (width, height) = (camera.viewport_width(), camera.viewport_height());

        UnitAnchor {
            center_x: ((ndc.x + 1.0) / 2.0) * width,
            center_y: ((1.0 - ndc.y) / 2.0) * height,
            radius_pixels: projected_radius(
                radius,
                scene_camera.position().distance(center),
                OrbitControls::FIELD_OF_VIEW_DEGREES,
                height,
            ),
            viewport_width: width,
            viewport_height: height,
            on_screen: ndc.z <= 1.0,
        }
    }

    fn placed_unit(&self, unit_id: &str) -> Option<&PlacedUnit> {
        self.layout().unit_named(unit_id)
    }

    fn detail_for(&self, distance: f64, camera: &BenchCamera) -> LevelOfDetail {
        let projected_pixels = projected_radius(
            self.layout().smallest_radius(),
            distance,
            camera.effective_field_of_view_degrees(),
            camera.viewport_height(),
        );

        LevelOfDetail::for_pixels(projected_pixels).min(self.detail_ceiling)
    }

    fn refresh_detail(&mut self, camera: &BenchCamera) -> bool {
        let chosen = self.detail_for(self.detail_distance(camera.distance(), camera), camera);
        let changed = chosen != self.detail;

        self.detail = chosen;

        changed
    }

    fn hit_distance_squared(origin: DVec3, direction: DVec3, center: DVec3, radius: f64) -> Option<f64> {
        let to_center = center - origin;
        let along = to_center.dot(direction);
        let across_squared = to_center.dot(to_center) - along * along;
        let radius_squared = radius * radius;

        if across_squared > radius_squared {
            return None;
        }

        let half_chord = (radius_squared - across_squared).sqrt();
        let (near, far) = (along - half_chord, along + half_chord);

        if far < 0.0 {
            return None;
        }

        let hit = origin + direction * if near < 0.0 { far } else { near };

        Some(hit.distance_squared(origin))
    }
}
