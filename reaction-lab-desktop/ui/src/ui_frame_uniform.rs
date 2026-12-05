#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct UiFrameUniform {
    pub(crate) viewport: [f32; 4],
    pub(crate) backdrop_rect: [f32; 4],
    pub(crate) page_color: [f32; 4],
    pub(crate) backdrop_flags: [f32; 4],
}
