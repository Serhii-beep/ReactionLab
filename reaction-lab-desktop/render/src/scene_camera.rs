use glam::dcamera::rh::proj::directx::perspective;
use glam::dcamera::rh::view::look_at_mat4;
use glam::{DVec3, Mat4, Vec3};

pub(crate) struct SceneCamera {
    position: DVec3,
    target: DVec3,
    aspect: f64,
}

impl SceneCamera {
    const VERTICAL_FIELD_OF_VIEW_DEGREES: f64 = 40.0;
    const NEAR: f64 = 0.1;
    const FAR: f64 = 200.0;
    const STARTING_POSITION: DVec3 = DVec3::new(0.0, 7.0, 14.0);
    const SMALLEST_FRAMED_RADIUS: f64 = 4.3;
    const FRAMING_MARGIN: f64 = 1.25;

    pub(crate) fn empty_bench(aspect: f64) -> Self {
        let target = DVec3::ZERO;
        let direction = (Self::STARTING_POSITION - target).normalize();
        let distance = Self::SMALLEST_FRAMED_RADIUS * Self::FRAMING_MARGIN * Self::distance_per_radius(aspect);

        Self { position: target + direction * distance, target, aspect }
    }

    pub(crate) fn position(&self) -> Vec3 {
        self.position.as_vec3()
    }

    pub(crate) fn forward(&self) -> Vec3 {
        (self.target - self.position).normalize().as_vec3()
    }

    pub(crate) fn view_projection(&self) -> Mat4 {
        let projection =
            perspective(Self::VERTICAL_FIELD_OF_VIEW_DEGREES.to_radians(), self.aspect, Self::NEAR, Self::FAR);

        (projection * look_at_mat4(self.position, self.target, DVec3::Y)).as_mat4()
    }

    fn distance_per_radius(aspect: f64) -> f64 {
        let half_height_tangent = (Self::VERTICAL_FIELD_OF_VIEW_DEGREES.to_radians() / 2.0).tan();
        let vertical = half_height_tangent.atan();
        let horizontal = (half_height_tangent * aspect).atan();

        1.0 / vertical.min(horizontal).sin()
    }
}
