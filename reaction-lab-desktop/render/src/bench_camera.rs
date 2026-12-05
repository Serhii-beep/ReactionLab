use glam::{DVec2, DVec3};

use crate::MouseButton;
use crate::bench_bounds::BenchBounds;
use crate::drag_gesture::DragGesture;
use crate::held_mouse_buttons::HeldMouseButtons;
use crate::orbit_controls::OrbitControls;
use crate::pointer_id::PointerId;
use crate::scene_camera::SceneCamera;
use crate::target_fence::TargetFence;

pub struct BenchCamera {
    controls: OrbitControls,
    gesture: DragGesture,
    held_buttons: HeldMouseButtons,
    pending_moves: Vec<(PointerId, DVec2)>,
    viewport_width: f64,
    viewport_height: f64,
    stage_scale: f64,
    bench_bounds: BenchBounds,
}

impl BenchCamera {
    const STARTING_POSITION: DVec3 = DVec3::new(0.0, 7.0, 14.0);
    const SMALLEST_FRAMED_RADIUS: f64 = 4.3;
    const FRAMING_MARGIN: f64 = 1.25;
    const SCROLL_PIXELS_PER_STEP: f64 = 30.0;

    pub fn new(viewport_width: f64, viewport_height: f64) -> Self {
        let mut camera = Self {
            controls: OrbitControls::new(Self::STARTING_POSITION, viewport_width / viewport_height),
            gesture: DragGesture::new(viewport_width, viewport_height),
            held_buttons: HeldMouseButtons::default(),
            pending_moves: Vec::new(),
            viewport_width,
            viewport_height,
            stage_scale: 1.0,
            bench_bounds: BenchBounds::EMPTY,
        };

        camera.frame(false);

        camera
    }

    pub fn resize(&mut self, viewport_width: f64, viewport_height: f64) {
        if viewport_width == self.viewport_width && viewport_height == self.viewport_height {
            return;
        }

        self.viewport_width = viewport_width;
        self.viewport_height = viewport_height;
        self.controls.set_aspect(viewport_width / viewport_height);
        self.frame(false);
    }

    pub fn is_dragging(&self) -> bool {
        self.gesture.is_active()
    }

    pub fn press(&mut self, button: MouseButton, cursor: DVec2) {
        let was_idle = self.held_buttons.is_empty();

        self.dispatch_moves();
        self.held_buttons = self.held_buttons.with(button, true);

        if was_idle {
            self.gesture.measure(self.viewport_width, self.viewport_height);
            self.gesture.begin(PointerId::Mouse, cursor, self.held_buttons, &mut self.controls);
        } else {
            self.gesture.move_pointer(PointerId::Mouse, cursor, self.held_buttons, &mut self.controls);
        }
    }

    pub fn release(&mut self, button: MouseButton, cursor: DVec2) {
        if !self.held_buttons.holds(button) {
            return;
        }

        self.dispatch_moves();
        self.held_buttons = self.held_buttons.with(button, false);

        if self.held_buttons.is_empty() {
            self.gesture.end(PointerId::Mouse);
        } else {
            self.gesture.move_pointer(PointerId::Mouse, cursor, self.held_buttons, &mut self.controls);
        }
    }

    pub fn move_cursor(&mut self, cursor: DVec2) {
        self.queue_move(PointerId::Mouse, cursor);
    }

    pub fn scroll(&mut self, scroll_pixels: f64, zooms_lens: bool, cursor: DVec2) {
        self.dispatch_moves();
        self.gesture.measure(self.viewport_width, self.viewport_height);

        let steps = scroll_pixels / Self::SCROLL_PIXELS_PER_STEP;
        let cursor = self.gesture.normalized(cursor);

        if zooms_lens {
            self.controls.zoom_by_steps(steps, cursor);
        } else {
            self.controls.dolly_by_steps(steps, cursor);
        }
    }

    pub fn touch_down(&mut self, finger: u64, location: DVec2) {
        self.dispatch_moves();
        self.gesture.measure(self.viewport_width, self.viewport_height);
        self.gesture.begin(PointerId::Finger(finger), location, HeldMouseButtons::default(), &mut self.controls);
    }

    pub fn touch_move(&mut self, finger: u64, location: DVec2) {
        self.queue_move(PointerId::Finger(finger), location);
    }

    pub fn touch_up(&mut self, finger: u64) {
        self.dispatch_moves();
        self.gesture.end(PointerId::Finger(finger));
    }

    pub fn cancel(&mut self) {
        self.pending_moves.clear();
        self.held_buttons = HeldMouseButtons::default();
        self.gesture.cancel();
    }

    pub fn update(&mut self, delta_seconds: f64) -> bool {
        self.dispatch_moves();

        let moved = self.controls.update(delta_seconds);

        self.gesture.allow_drag();

        moved
    }

    pub(crate) fn scene_camera(&self) -> SceneCamera {
        SceneCamera::new(
            self.controls.camera_position(),
            self.controls.target(),
            self.controls.aspect(),
            self.controls.effective_field_of_view_degrees(),
        )
    }

    pub(crate) fn stage_scale(&self) -> f64 {
        self.stage_scale
    }

    pub(crate) fn viewport_width(&self) -> f64 {
        self.viewport_width
    }

    pub(crate) fn viewport_height(&self) -> f64 {
        self.viewport_height
    }

    pub(crate) fn distance(&self) -> f64 {
        self.controls.distance()
    }

    pub(crate) fn effective_field_of_view_degrees(&self) -> f64 {
        self.controls.effective_field_of_view_degrees()
    }

    pub(crate) fn frame_bench(&mut self, bounds: BenchBounds, animated: bool) -> f64 {
        self.bench_bounds = bounds;

        self.frame(animated)
    }

    pub(crate) fn focus(&mut self, center: DVec3, radius: f64, margin: f64, animated: bool) {
        let aspect = self.viewport_width / self.viewport_height;
        let distance =
            radius * margin * Self::distance_per_radius(self.controls.effective_field_of_view_degrees(), aspect);

        self.controls.aim_at(center, animated);
        self.controls.dolly_to(distance, animated);
    }

    fn frame(&mut self, animated: bool) -> f64 {
        let aspect = self.viewport_width / self.viewport_height;
        let center = self.bench_bounds.center();
        let framed_radius =
            self.bench_bounds.bounding_radius().max(Self::SMALLEST_FRAMED_RADIUS) * Self::FRAMING_MARGIN;
        let distance =
            framed_radius * Self::distance_per_radius(self.controls.effective_field_of_view_degrees(), aspect);
        let reference_distance = Self::SMALLEST_FRAMED_RADIUS
            * Self::FRAMING_MARGIN
            * Self::distance_per_radius(OrbitControls::FIELD_OF_VIEW_DEGREES, aspect);

        self.controls.fence_in(TargetFence::around(&self.bench_bounds, center));
        self.controls.aim_at(center, animated);
        self.controls.dolly_to(distance, animated);
        self.stage_scale = distance / reference_distance;

        distance
    }

    fn queue_move(&mut self, id: PointerId, position: DVec2) {
        if !self.gesture.holds(id) {
            return;
        }

        match self.pending_moves.iter_mut().find(|(pending_id, _)| *pending_id == id) {
            Some((_, pending_position)) => *pending_position = position,
            None => self.pending_moves.push((id, position)),
        }
    }

    fn dispatch_moves(&mut self) {
        for (id, position) in std::mem::take(&mut self.pending_moves) {
            self.gesture.move_pointer(id, position, self.held_buttons, &mut self.controls);
        }
    }

    fn distance_per_radius(field_of_view_degrees: f64, aspect: f64) -> f64 {
        let half_height_tangent = (field_of_view_degrees.to_radians() / 2.0).tan();
        let vertical = half_height_tangent.atan();
        let horizontal = (half_height_tangent * aspect).atan();

        1.0 / vertical.min(horizontal).sin()
    }
}
