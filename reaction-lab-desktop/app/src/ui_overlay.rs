use reaction_lab_render::{FrameOverlay, wgpu};
use reaction_lab_ui::Ui;
use winit::window::Window;

use crate::lab_message::LabMessage;

pub(crate) struct UiOverlay<'a> {
    pub(crate) ui: &'a mut Ui<LabMessage>,
    pub(crate) device: &'a wgpu::Device,
    pub(crate) window: &'a Window,
}

impl FrameOverlay for UiOverlay<'_> {
    fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, surface: &wgpu::TextureView, canvas: &wgpu::TextureView) {
        self.ui.render(self.device, encoder, surface, Some(canvas));
    }

    fn before_present(&mut self) {
        self.window.pre_present_notify();
    }
}
