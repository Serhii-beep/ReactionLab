use glam::{Mat4, Vec4};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct ShadowView {
    pub(crate) view: Mat4,
    pub(crate) projection: Mat4,
    pub(crate) depth_range: Vec4,
}
