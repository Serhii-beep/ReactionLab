use glam::{Mat4, Vec4};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct GasVolumeSettings {
    pub(crate) projection_inverse: Mat4,
    pub(crate) camera_world: Mat4,
    pub(crate) grid: Vec4,
    pub(crate) origin: Vec4,
    pub(crate) mist: Vec4,
    pub(crate) light: Vec4,
    pub(crate) camera: Vec4,
    pub(crate) key_light: Vec4,
    pub(crate) sky_light: Vec4,
    pub(crate) flame_light: Vec4,
    pub(crate) particle_albedo: Vec4,
}
