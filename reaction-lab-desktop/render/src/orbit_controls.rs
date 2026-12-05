use std::f64::consts::{PI, TAU};

use glam::{DVec2, DVec3};

use crate::smooth_damp::{smooth_damp, smooth_damp_point};
use crate::spherical::Spherical;
use crate::target_fence::TargetFence;

pub(crate) struct OrbitControls {
    spherical: Spherical,
    spherical_end: Spherical,
    target: DVec3,
    target_end: DVec3,
    zoom: f64,
    zoom_end: f64,
    camera_zoom: f64,
    camera_position: DVec3,
    camera_right: DVec3,
    camera_up: DVec3,
    theta_velocity: f64,
    phi_velocity: f64,
    radius_velocity: f64,
    target_velocity: DVec3,
    zoom_velocity: f64,
    user_rotating: bool,
    user_dollying: bool,
    user_trucking: bool,
    user_zooming: bool,
    needs_update: bool,
    last_distance: f64,
    unfollowed_dolly_distance: f64,
    dolly_cursor: DVec2,
    fence: TargetFence,
    aspect: f64,
    took_over: bool,
}

impl OrbitControls {
    pub(crate) const FIELD_OF_VIEW_DEGREES: f64 = 40.0;
    const RADIANS_PER_DEGREE: f64 = PI / 180.0;
    const DEGREES_PER_RADIAN: f64 = 180.0 / PI;
    const SMOOTH_TIME: f64 = 0.3;
    const DRAGGING_SMOOTH_TIME: f64 = 0.05;
    const MIN_DISTANCE: f64 = 3.0;
    const MAX_DISTANCE: f64 = 120.0;
    const MIN_POLAR: f64 = 8.0 * Self::RADIANS_PER_DEGREE;
    const MAX_POLAR: f64 = 87.0 * Self::RADIANS_PER_DEGREE;
    const MIN_ZOOM: f64 = 0.01;
    const TRUCK_SPEED: f64 = 2.0;
    const DOLLY_BASE: f64 = 0.95;
    const SETTLED: f64 = 0.00001;
    const REST_THRESHOLD: f64 = 0.01;

    pub(crate) fn new(camera_position: DVec3, aspect: f64) -> Self {
        let spherical = Spherical::from_offset(camera_position);
        let mut controls = Self {
            spherical,
            spherical_end: spherical,
            target: DVec3::ZERO,
            target_end: DVec3::ZERO,
            zoom: 1.0,
            zoom_end: 1.0,
            camera_zoom: 1.0,
            camera_position,
            camera_right: DVec3::X,
            camera_up: DVec3::Y,
            theta_velocity: 0.0,
            phi_velocity: 0.0,
            radius_velocity: 0.0,
            target_velocity: DVec3::ZERO,
            zoom_velocity: 0.0,
            user_rotating: false,
            user_dollying: false,
            user_trucking: false,
            user_zooming: false,
            needs_update: true,
            last_distance: spherical.radius,
            unfollowed_dolly_distance: 0.0,
            dolly_cursor: DVec2::ZERO,
            fence: TargetFence::OPEN,
            aspect,
            took_over: false,
        };

        controls.update(0.0);

        controls
    }

    pub(crate) fn camera_position(&self) -> DVec3 {
        self.camera_position
    }

    pub(crate) fn target(&self) -> DVec3 {
        self.target
    }

    pub(crate) fn current_pose(&self) -> (DVec3, DVec3) {
        (self.spherical.offset() + self.target, self.target)
    }

    pub(crate) fn take_took_over(&mut self) -> bool {
        std::mem::take(&mut self.took_over)
    }

    pub(crate) fn look_from(&mut self, position: DVec3, target: DVec3) {
        self.user_rotating = false;
        self.user_dollying = false;
        self.user_trucking = false;
        self.unfollowed_dolly_distance = 0.0;
        self.target_end = target;
        self.spherical_end = Spherical::from_offset(position - target);
        self.needs_update = true;
        self.target = self.target_end;
        self.spherical = self.spherical_end;
    }

    pub(crate) fn distance(&self) -> f64 {
        self.spherical.radius
    }

    pub(crate) fn aspect(&self) -> f64 {
        self.aspect
    }

    pub(crate) fn set_aspect(&mut self, aspect: f64) {
        self.aspect = aspect;
    }

    pub(crate) fn effective_field_of_view_degrees(&self) -> f64 {
        Self::DEGREES_PER_RADIAN
            * 2.0
            * ((Self::RADIANS_PER_DEGREE * 0.5 * Self::FIELD_OF_VIEW_DEGREES).tan() / self.camera_zoom).atan()
    }

    pub(crate) fn fence_in(&mut self, fence: TargetFence) {
        self.fence = fence;
        self.target_end = fence.clamp(self.target_end);
        self.needs_update = true;
    }

    pub(crate) fn aim_at(&mut self, target: DVec3, animated: bool) {
        let position = self.spherical_end.offset() + self.target_end;

        self.user_rotating = false;
        self.user_dollying = false;
        self.user_trucking = false;
        self.unfollowed_dolly_distance = 0.0;
        self.target_end = target;
        self.spherical_end = Spherical::from_offset(position - target);
        self.needs_update = true;

        if animated {
            self.normalize_rotations();
        } else {
            self.target = self.target_end;
            self.spherical = self.spherical_end;
        }

        let resting = Self::rests(self.target.x, self.target_end.x)
            && Self::rests(self.target.y, self.target_end.y)
            && Self::rests(self.target.z, self.target_end.z)
            && Self::rests(self.spherical.theta, self.spherical_end.theta)
            && Self::rests(self.spherical.phi, self.spherical_end.phi)
            && Self::rests(self.spherical.radius, self.spherical_end.radius);

        self.took_over |= animated && !resting;
        self.spherical_end.phi = self.spherical_end.phi.clamp(Self::MIN_POLAR, Self::MAX_POLAR);
    }

    pub(crate) fn dolly_to(&mut self, distance: f64, animated: bool) {
        self.user_dollying = false;
        self.unfollowed_dolly_distance = 0.0;
        self.spherical_end.radius = distance.clamp(Self::MIN_DISTANCE, Self::MAX_DISTANCE);
        self.needs_update = true;

        if !animated {
            self.spherical.radius = self.spherical_end.radius;
        }

        self.took_over |= animated && !Self::rests(self.spherical.radius, self.spherical_end.radius);
    }

    pub(crate) fn stop_rotating(&mut self) {
        self.spherical_end.theta = self.spherical.theta;
        self.spherical_end.phi = self.spherical.phi;
        self.theta_velocity = 0.0;
        self.phi_velocity = 0.0;
    }

    pub(crate) fn stop_trucking(&mut self) {
        self.target_end = self.target;
        self.target_velocity = DVec3::ZERO;
    }

    pub(crate) fn stop_dollying(&mut self) {
        self.spherical_end.radius = self.spherical.radius;
        self.radius_velocity = 0.0;
    }

    pub(crate) fn rotate_by_drag(&mut self, drag: DVec2, element_height: f64) {
        let azimuth = TAU * drag.x / element_height;
        let polar = TAU * drag.y / element_height;

        self.spherical_end.theta += azimuth;
        self.spherical_end.phi = (self.spherical_end.phi + polar).clamp(Self::MIN_POLAR, Self::MAX_POLAR);
        self.spherical_end.make_safe();
        self.needs_update = true;
        self.user_rotating = true;
        self.took_over = true;
    }

    pub(crate) fn dolly_by_steps(&mut self, steps: f64, cursor: DVec2) {
        let last_distance = self.spherical_end.radius;
        let distance = self.spherical_end.radius * Self::DOLLY_BASE.powf(-steps);
        let clamped_distance = distance.clamp(Self::MIN_DISTANCE, Self::MAX_DISTANCE);

        self.spherical_end.radius = clamped_distance;
        self.needs_update = true;
        self.unfollowed_dolly_distance += clamped_distance - last_distance;
        self.dolly_cursor = cursor;
        self.user_dollying = true;
        self.took_over = true;
    }

    pub(crate) fn zoom_by_steps(&mut self, steps: f64, cursor: DVec2) {
        let zoom = self.zoom * Self::DOLLY_BASE.powf(steps);

        self.zoom_end = zoom.max(Self::MIN_ZOOM);
        self.needs_update = true;
        self.dolly_cursor = cursor;
        self.user_zooming = true;
        self.took_over = true;
    }

    pub(crate) fn truck_by_drag(&mut self, drag: DVec2, element_height: f64) {
        let field_of_view = self.effective_field_of_view_degrees() * Self::RADIANS_PER_DEGREE;
        let target_distance = (self.camera_position - self.target).length() * (field_of_view * 0.5).tan();
        let truck = Self::TRUCK_SPEED * drag.x * target_distance / element_height;
        let pedestal = Self::TRUCK_SPEED * drag.y * target_distance / element_height;
        let destination = self.target_end + (self.camera_right * truck + self.camera_up * -pedestal);

        self.target_end = self.fence.enclose(self.target_end, destination - self.target_end);
        self.needs_update = true;
        self.user_trucking = true;
        self.took_over = true;
    }

    pub(crate) fn update(&mut self, delta_seconds: f64) -> bool {
        let delta_theta = self.spherical_end.theta - self.spherical.theta;
        let delta_phi = self.spherical_end.phi - self.spherical.phi;
        let delta_radius = self.spherical_end.radius - self.spherical.radius;
        let delta_target = self.target_end - self.target;
        let delta_zoom = self.zoom_end - self.zoom;
        let rotation_time = Self::smooth_time(self.user_rotating);

        if Self::settled(delta_theta) {
            self.theta_velocity = 0.0;
            self.spherical.theta = self.spherical_end.theta;
        } else {
            self.spherical.theta = smooth_damp(
                self.spherical.theta,
                self.spherical_end.theta,
                &mut self.theta_velocity,
                rotation_time,
                delta_seconds,
            );
            self.needs_update = true;
        }

        if Self::settled(delta_phi) {
            self.phi_velocity = 0.0;
            self.spherical.phi = self.spherical_end.phi;
        } else {
            self.spherical.phi = smooth_damp(
                self.spherical.phi,
                self.spherical_end.phi,
                &mut self.phi_velocity,
                rotation_time,
                delta_seconds,
            );
            self.needs_update = true;
        }

        if Self::settled(delta_radius) {
            self.radius_velocity = 0.0;
            self.spherical.radius = self.spherical_end.radius;
        } else {
            self.spherical.radius = smooth_damp(
                self.spherical.radius,
                self.spherical_end.radius,
                &mut self.radius_velocity,
                Self::smooth_time(self.user_dollying),
                delta_seconds,
            );
            self.needs_update = true;
        }

        if Self::settled(delta_target.x) && Self::settled(delta_target.y) && Self::settled(delta_target.z) {
            self.target_velocity = DVec3::ZERO;
            self.target = self.target_end;
        } else {
            smooth_damp_point(
                &mut self.target,
                self.target_end,
                &mut self.target_velocity,
                Self::smooth_time(self.user_trucking),
                delta_seconds,
            );
            self.needs_update = true;
        }

        if Self::settled(delta_zoom) {
            self.zoom_velocity = 0.0;
            self.zoom = self.zoom_end;
        } else {
            self.zoom = smooth_damp(
                self.zoom,
                self.zoom_end,
                &mut self.zoom_velocity,
                Self::smooth_time(self.user_zooming),
                delta_seconds,
            );
        }

        if self.unfollowed_dolly_distance != 0.0 {
            self.follow_dolly_cursor();
        }

        if self.camera_zoom != self.zoom {
            self.camera_zoom = self.zoom;
            self.needs_update = true;
        }

        self.spherical.make_safe();
        self.camera_position = self.spherical.offset() + self.target;
        (self.camera_right, self.camera_up) = Self::camera_axes(self.camera_position, self.target);

        let updated = self.needs_update;

        self.last_distance = self.spherical.radius;
        self.needs_update = false;

        updated
    }

    fn normalize_rotations(&mut self) {
        self.spherical_end.theta = ((self.spherical_end.theta % TAU) + TAU) % TAU;

        if self.spherical_end.theta > PI {
            self.spherical_end.theta -= TAU;
        }

        self.spherical.theta += TAU * ((self.spherical_end.theta - self.spherical.theta) / TAU + 0.5).floor();
    }

    fn follow_dolly_cursor(&mut self) {
        let dolly_amount = self.spherical.radius - self.last_distance;
        let camera_direction = -(self.spherical.offset() * (1.0 / self.spherical.radius));
        let mut screen_right = camera_direction.cross(DVec3::Y).normalize_or_zero();

        if screen_right.length_squared() == 0.0 {
            screen_right.x = 1.0;
        }

        let screen_up = screen_right.cross(camera_direction);
        let half_view_height =
            self.spherical_end.radius * (self.effective_field_of_view_degrees() * Self::RADIANS_PER_DEGREE * 0.5).tan();
        let previous_radius = self.spherical_end.radius - dolly_amount;
        let lerp_ratio = (previous_radius - self.spherical_end.radius) / self.spherical_end.radius;
        let cursor_point = self.target_end
            + screen_right * (self.dolly_cursor.x * half_view_height * self.aspect)
            + screen_up * (self.dolly_cursor.y * half_view_height);
        let target_end = self.fence.clamp(self.target_end.lerp(cursor_point, lerp_ratio));

        self.target += target_end - self.target_end;
        self.target_end = target_end;
        self.unfollowed_dolly_distance -= dolly_amount;

        if Self::settled(self.unfollowed_dolly_distance) {
            self.unfollowed_dolly_distance = 0.0;
        }
    }

    fn camera_axes(position: DVec3, target: DVec3) -> (DVec3, DVec3) {
        let backward = (position - target).normalize_or(DVec3::Z);
        let right = DVec3::Y.cross(backward).normalize_or_zero();

        (right, backward.cross(right))
    }

    fn smooth_time(user_controlled: bool) -> f64 {
        if user_controlled { Self::DRAGGING_SMOOTH_TIME } else { Self::SMOOTH_TIME }
    }

    fn rests(value: f64, end: f64) -> bool {
        (value - end).abs() < Self::REST_THRESHOLD
    }

    fn settled(difference: f64) -> bool {
        difference.abs() < Self::SETTLED
    }
}
