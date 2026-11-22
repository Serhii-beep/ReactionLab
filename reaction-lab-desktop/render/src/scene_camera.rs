use glam::dcamera::rh::proj::directx::perspective;
use glam::dcamera::rh::view::look_at_mat4;
use glam::{DVec3, Mat4, Vec3};

pub(crate) struct SceneCamera {
    position: DVec3,
    target: DVec3,
    aspect: f64,
    field_of_view_degrees: f64,
}

impl SceneCamera {
    const NEAR: f64 = 0.1;
    const FAR: f64 = 200.0;

    pub(crate) fn new(position: DVec3, target: DVec3, aspect: f64, field_of_view_degrees: f64) -> Self {
        Self { position, target, aspect, field_of_view_degrees }
    }

    pub(crate) fn position(&self) -> Vec3 {
        self.position.as_vec3()
    }

    pub(crate) fn forward(&self) -> Vec3 {
        (self.target - self.position).normalize().as_vec3()
    }

    pub(crate) fn view_projection(&self) -> Mat4 {
        let projection = perspective(self.field_of_view_degrees.to_radians(), self.aspect, Self::NEAR, Self::FAR);

        (projection * look_at_mat4(self.position, self.target, DVec3::Y)).as_mat4()
    }
}
