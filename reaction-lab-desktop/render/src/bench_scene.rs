use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use glam::{DVec2, DVec3};

use crate::atom_labels::AtomLabels;
use crate::bench_layout::BenchLayout;
use crate::highlight_fade::HighlightFade;
use crate::label_ink::LabelInk;
use crate::label_placement::LabelPlacement;
use crate::orbit_controls::OrbitControls;
use crate::outlined_bond::OutlinedBond;
use crate::screen_projection::{projected_radius, world_per_pixel};
use crate::selection_outline::SelectionOutline;
use crate::{BenchCamera, LayoutUnit, LevelOfDetail, PlacedUnit, UnitAnchor};

static LAYOUT_REVISIONS: AtomicU64 = AtomicU64::new(1);

pub struct BenchScene {
    layout: BenchLayout,
    labels: AtomLabels,
    outlined_bonds: Vec<OutlinedBond>,
    highlight: HighlightFade,
    detail: LevelOfDetail,
    detail_ceiling: LevelOfDetail,
    camera_was_moving: bool,
    layout_revision: u64,
}

impl Default for BenchScene {
    fn default() -> Self {
        let layout = BenchLayout::empty();

        Self {
            labels: AtomLabels::of(&layout),
            outlined_bonds: Vec::new(),
            layout,
            highlight: HighlightFade::new(),
            detail: LevelOfDetail::High,
            detail_ceiling: LevelOfDetail::High,
            camera_was_moving: false,
            layout_revision: LAYOUT_REVISIONS.fetch_add(1, Ordering::Relaxed),
        }
    }
}

impl BenchScene {
    const FOCUS_MARGIN: f64 = 2.4;
    const OUTLINE_PIXELS: f64 = 2.5;
    const ANCHOR_MARGIN: f64 = 1.5;

    pub fn set_units(&mut self, units: &[LayoutUnit], camera: &mut BenchCamera, animated: bool) {
        self.layout = BenchLayout::of(units);
        self.labels = AtomLabels::of(&self.layout);
        self.outlined_bonds = OutlinedBond::all_of(&self.layout);
        self.layout_revision = LAYOUT_REVISIONS.fetch_add(1, Ordering::Relaxed);

        let distance = camera.frame_bench(self.layout.bounds, animated);

        self.detail = self.detail_for(distance, camera);
    }

    pub fn frame(&self, camera: &mut BenchCamera, animated: bool) {
        camera.frame_bench(self.layout.bounds, animated);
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

        let scene_camera = camera.scene_camera();
        let origin = scene_camera.position();
        let direction =
            scene_camera.ray_direction(DVec2::new((cursor.x / width) * 2.0 - 1.0, -(cursor.y / height) * 2.0 + 1.0));
        let mut nearest = None;
        let mut best = f64::INFINITY;

        for atom in &self.layout.atoms {
            if let Some(distance) = Self::hit_distance_squared(origin, direction, atom.position, atom.radius)
                && distance < best
            {
                best = distance;
                nearest = Some(atom.unit_index);
            }
        }

        nearest.map(|unit| &self.layout.units[unit])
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

    pub fn update(&mut self, delta_seconds: f64, camera_moved: bool, camera: &BenchCamera) -> bool {
        let fading = self.highlight.update(delta_seconds);
        let settled = self.camera_was_moving && !camera_moved;

        self.camera_was_moving = camera_moved;

        let detail_changed = settled && self.refresh_detail(camera);

        fading || detail_changed
    }

    pub(crate) fn layout(&self) -> &BenchLayout {
        &self.layout
    }

    pub(crate) fn layout_revision(&self) -> u64 {
        self.layout_revision
    }

    pub(crate) fn detail(&self) -> LevelOfDetail {
        self.detail
    }

    pub(crate) fn outline(&self, camera: &BenchCamera) -> SelectionOutline {
        let thickness = Self::OUTLINE_PIXELS
            * world_per_pixel(camera.distance(), OrbitControls::FIELD_OF_VIEW_DEGREES, camera.viewport_height());

        SelectionOutline::of(&self.layout, &self.outlined_bonds, self.highlight.level_by_unit_id(), thickness)
    }

    pub(crate) fn label_placements(&self, camera: &BenchCamera, ink: &LabelInk) -> Vec<LabelPlacement> {
        self.labels.placements(&self.layout, &camera.scene_camera(), camera.viewport_height(), ink)
    }

    fn placed_unit(&self, unit_id: &str) -> Option<&PlacedUnit> {
        self.layout.units.iter().find(|unit| unit.id == unit_id)
    }

    fn detail_for(&self, distance: f64, camera: &BenchCamera) -> LevelOfDetail {
        let projected_pixels = projected_radius(
            self.layout.smallest_radius(),
            distance,
            camera.effective_field_of_view_degrees(),
            camera.viewport_height(),
        );

        LevelOfDetail::for_pixels(projected_pixels).min(self.detail_ceiling)
    }

    fn refresh_detail(&mut self, camera: &BenchCamera) -> bool {
        let chosen = self.detail_for(camera.distance(), camera);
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
