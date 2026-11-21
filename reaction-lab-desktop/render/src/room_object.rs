use glam::{DMat3, DMat4, Mat4, Vec4};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct RoomObject {
    model: Mat4,
    normal_matrix: Mat4,
    emission_normal_sign: Vec4,
}

impl RoomObject {
    pub(crate) fn new(model: DMat4, emission: f32, inside_out: bool) -> Self {
        let normal_matrix = DMat4::from_mat3(DMat3::from_mat4(model).inverse().transpose());

        Self {
            model: model.as_mat4(),
            normal_matrix: normal_matrix.as_mat4(),
            emission_normal_sign: Vec4::new(emission, if inside_out { -1.0 } else { 1.0 }, 0.0, 0.0),
        }
    }
}
