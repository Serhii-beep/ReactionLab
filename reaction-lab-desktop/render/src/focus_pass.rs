pub(crate) struct FocusPass {
    pub(crate) pipeline: &'static str,
    pub(crate) target: usize,
    pub(crate) bind_group: wgpu::BindGroup,
}
