use glam::dcamera::rh::proj::directx::perspective;
use glam::dcamera::rh::view::look_at_mat4;
use glam::{DMat4, DVec2, DVec3, DVec4, Mat4};

pub(crate) struct SceneCamera {
    position: DVec3,
    target: DVec3,
    aspect: f64,
    field_of_view_degrees: f64,
    lens_shift_pixels: f64,
    viewport_height: f64,
}

impl SceneCamera {
    pub(crate) const NEAR: f64 = 0.1;
    pub(crate) const FAR: f64 = 200.0;

    pub(crate) fn new(position: DVec3, target: DVec3, aspect: f64, field_of_view_degrees: f64) -> Self {
        Self { position, target, aspect, field_of_view_degrees, lens_shift_pixels: 0.0, viewport_height: 1.0 }
    }

    pub(crate) fn with_lens_shift(self, lens_shift_pixels: f64, viewport_height: f64) -> Self {
        Self { lens_shift_pixels, viewport_height, ..self }
    }

    pub(crate) fn position(&self) -> DVec3 {
        self.position
    }

    pub(crate) fn forward(&self) -> DVec3 {
        (self.target - self.position).normalize()
    }

    pub(crate) fn right(&self) -> DVec3 {
        DVec3::Y.cross(-self.forward()).normalize()
    }

    pub(crate) fn up(&self) -> DVec3 {
        (-self.forward()).cross(self.right())
    }

    pub(crate) fn view(&self) -> DMat4 {
        look_at_mat4(self.position, self.target, DVec3::Y)
    }

    pub(crate) fn projection(&self) -> DMat4 {
        if self.lens_shift_pixels == 0.0 {
            return perspective(self.field_of_view_degrees.to_radians(), self.aspect, Self::NEAR, Self::FAR);
        }

        let (left, right, top, bottom) = self.frustum();
        let depth = Self::FAR / (Self::NEAR - Self::FAR);

        DMat4::from_cols(
            DVec4::new(2.0 * Self::NEAR / (right - left), 0.0, 0.0, 0.0),
            DVec4::new(0.0, 2.0 * Self::NEAR / (top - bottom), 0.0, 0.0),
            DVec4::new((right + left) / (right - left), (top + bottom) / (top - bottom), depth, -1.0),
            DVec4::new(0.0, 0.0, depth * Self::NEAR, 0.0),
        )
    }

    pub(crate) fn view_projection(&self) -> Mat4 {
        (self.projection() * self.view()).as_mat4()
    }

    pub(crate) fn ray_direction(&self, ndc: DVec2) -> DVec3 {
        let far_point = (self.projection() * self.view()).inverse() * DVec4::new(ndc.x, ndc.y, 1.0, 1.0);

        (far_point.truncate() / far_point.w - self.position).normalize()
    }

    pub(crate) fn webgl_projection(&self) -> DMat4 {
        let (left, right, top, bottom) = self.frustum();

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

    fn frustum(&self) -> (f64, f64, f64, f64) {
        let mut top = Self::NEAR * (std::f64::consts::PI / 180.0 * 0.5 * self.field_of_view_degrees).tan();
        let height = 2.0 * top;
        let width = self.aspect * height;
        let left = -0.5 * width;

        if self.lens_shift_pixels != 0.0 {
            top -= self.lens_shift_pixels * height / self.viewport_height;
        }

        (left, left + width, top, top - height)
    }
}
