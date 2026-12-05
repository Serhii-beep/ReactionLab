use glam::{DVec2, DVec3};

use crate::MouseButton;
use crate::bench_bounds::BenchBounds;
use crate::bench_camera_pose::BenchCameraPose;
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
    height_share: f64,
    lens_shift_pixels: f64,
    press_origin: Option<DVec2>,
    press_dragged: bool,
}

impl BenchCamera {
    pub(crate) const SMALLEST_FRAMED_RADIUS: f64 = 4.3;
    pub(crate) const FRAMING_MARGIN: f64 = 1.25;
    const STARTING_POSITION: DVec3 = DVec3::new(0.0, 7.0, 14.0);
    const MIN_DISTANCE: f64 = 3.0;
    const MAX_DISTANCE: f64 = 120.0;
    const DRAG_SLOP: f64 = 4.0;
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
            height_share: 1.0,
            lens_shift_pixels: 0.0,
            press_origin: None,
            press_dragged: false,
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

        self.begin_press(cursor);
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
            self.press_origin = None;
            self.gesture.end(PointerId::Mouse);
        } else {
            self.gesture.move_pointer(PointerId::Mouse, cursor, self.held_buttons, &mut self.controls);
        }
    }

    pub fn move_cursor(&mut self, cursor: DVec2) {
        self.track_press(cursor);
        self.queue_move(PointerId::Mouse, cursor);
    }

    pub fn scroll(&mut self, scroll_pixels: f64, zooms_lens: bool, cursor: DVec2) {
        self.dispatch_moves();
        self.gesture.measure(self.viewport_width, self.viewport_height);

        let steps = scroll_pixels / Self::SCROLL_PIXELS_PER_STEP;
        let cursor = self.gesture.normalized(DVec2::new(cursor.x, cursor.y + self.lens_shift_pixels));

        if zooms_lens {
            self.controls.zoom_by_steps(steps, cursor);
        } else {
            self.controls.dolly_by_steps(steps, cursor);
        }
    }

    pub fn touch_down(&mut self, finger: u64, location: DVec2) {
        self.begin_press(location);
        self.dispatch_moves();
        self.gesture.measure(self.viewport_width, self.viewport_height);
        self.gesture.begin(PointerId::Finger(finger), location, HeldMouseButtons::default(), &mut self.controls);
    }

    pub fn touch_move(&mut self, finger: u64, location: DVec2) {
        self.track_press(location);
        self.queue_move(PointerId::Finger(finger), location);
    }

    pub fn touch_up(&mut self, finger: u64) {
        self.dispatch_moves();
        self.gesture.end(PointerId::Finger(finger));

        if !self.gesture.is_active() {
            self.press_origin = None;
        }
    }

    pub fn cancel(&mut self) {
        self.pending_moves.clear();
        self.held_buttons = HeldMouseButtons::default();
        self.press_origin = None;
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
        .with_lens_shift(self.lens_shift_pixels, self.viewport_height)
    }

    pub(crate) fn current_pose(&self) -> BenchCameraPose {
        let (position, target) = self.controls.current_pose();

        BenchCameraPose { position, target }
    }

    pub(crate) fn look_from(&mut self, position: DVec3, target: DVec3) {
        let offset = position - target;
        let length = offset.length();
        let clamped = length.clamp(Self::MIN_DISTANCE, Self::MAX_DISTANCE);

        self.controls.look_from(target + offset * (1.0 / if length == 0.0 { 1.0 } else { length }) * clamped, target);
    }

    pub(crate) fn take_took_over(&mut self) -> bool {
        self.controls.take_took_over()
    }

    pub(crate) fn pressed_in_place(&self) -> bool {
        self.press_origin.is_some() && !self.press_dragged
    }

    pub(crate) fn set_lens(&mut self, lens_shift_pixels: f64, height_share: f64) {
        self.lens_shift_pixels = lens_shift_pixels;
        self.height_share = height_share;
    }

    pub(crate) fn distance_per_framed_radius(&self, height_share: f64) -> f64 {
        Self::distance_per_radius(
            self.controls.effective_field_of_view_degrees(),
            self.viewport_width / self.viewport_height,
            height_share,
        )
    }

    pub(crate) fn fence_bench(&mut self, bounds: BenchBounds) -> f64 {
        self.bench_bounds = bounds;

        let (center, distance) = self.framing();

        self.controls.fence_in(TargetFence::around(&self.bench_bounds, center));
        self.stage_scale = distance / self.reference_distance();

        distance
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
        let distance = radius * margin * self.distance_per_framed_radius(self.height_share);

        self.controls.aim_at(center, animated);
        self.controls.dolly_to(distance, animated);
    }

    fn frame(&mut self, animated: bool) -> f64 {
        let (center, distance) = self.framing();

        self.controls.fence_in(TargetFence::around(&self.bench_bounds, center));
        self.controls.aim_at(center, animated);
        self.controls.dolly_to(distance, animated);
        self.stage_scale = distance / self.reference_distance();

        distance
    }

    fn framing(&self) -> (DVec3, f64) {
        let framed_radius =
            self.bench_bounds.bounding_radius().max(Self::SMALLEST_FRAMED_RADIUS) * Self::FRAMING_MARGIN;

        (self.bench_bounds.center(), framed_radius * self.distance_per_framed_radius(self.height_share))
    }

    fn reference_distance(&self) -> f64 {
        Self::SMALLEST_FRAMED_RADIUS
            * Self::FRAMING_MARGIN
            * Self::distance_per_radius(
                OrbitControls::FIELD_OF_VIEW_DEGREES,
                self.viewport_width / self.viewport_height,
                1.0,
            )
    }

    fn begin_press(&mut self, cursor: DVec2) {
        if self.press_origin.is_none() {
            self.press_origin = Some(cursor);
            self.press_dragged = false;
        }
    }

    fn track_press(&mut self, cursor: DVec2) {
        if let Some(origin) = self.press_origin
            && origin.distance(cursor) > Self::DRAG_SLOP
        {
            self.press_dragged = true;
        }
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

    fn distance_per_radius(field_of_view_degrees: f64, aspect: f64, height_share: f64) -> f64 {
        let half_height_tangent = (field_of_view_degrees.to_radians() / 2.0).tan();
        let vertical = (half_height_tangent * height_share).atan();
        let horizontal = (half_height_tangent * aspect).atan();

        1.0 / vertical.min(horizontal).sin()
    }
}
