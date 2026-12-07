use reaction_lab_render::FrameOverlay;
use reaction_lab_render::wgpu;

pub(crate) struct EmptyOverlay;

impl FrameOverlay for EmptyOverlay {
    fn draw(&mut self, _encoder: &mut wgpu::CommandEncoder, _surface: &wgpu::TextureView, _canvas: &wgpu::TextureView) {
    }

    fn before_present(&mut self) {}
}
