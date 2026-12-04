use glam::dcamera::rh::proj::directx::perspective;
use glam::dcamera::rh::view::look_at_mat4;
use glam::{DMat4, DVec3, DVec4, Mat4, Vec3};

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

    pub(crate) fn webgl_projection(&self) -> DMat4 {
        let top = Self::NEAR * (std::f64::consts::PI / 180.0 * 0.5 * self.field_of_view_degrees).tan();
        let height = 2.0 * top;
        let width = self.aspect * height;
        let left = -0.5 * width;
        let right = left + width;
        let bottom = top - height;

        DMat4::from_cols(
            DVec4::new(2.0 * Self::NEAR / (right - left), 0.0, 0.0, 0.0),
            DVec4::new(0.0, 2.0 * Self::NEAR / (top - bottom), 0.0, 0.0),
            DVec4::new(
                (right + left) / (right - left),
                (top + bottom) / (top - bottom),
                -(Self::FAR + Self::NEAR) / (Self::FAR - Self::NEAR),
                -1.0,
            ),
            DVec4::new(0.0, 0.0, -2.0 * Self::FAR * Self::NEAR / (Self::FAR - Self::NEAR), 0.0),
        )
    }
}
