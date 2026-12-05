use glam::Vec4;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct SparkSettings {
    pub(crate) grid: Vec4,
    pub(crate) timing: Vec4,
    pub(crate) origin: Vec4,
}
