pub trait FrameOverlay {
    fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, surface: &wgpu::TextureView, canvas: &wgpu::TextureView);

    fn before_present(&mut self);
}
