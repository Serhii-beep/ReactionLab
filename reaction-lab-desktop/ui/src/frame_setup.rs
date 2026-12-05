use crate::rgba::Rgba;
use crate::ui_rect::UiRect;

#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameSetup {
    pub(crate) surface_size: (u32, u32),
    pub(crate) backdrop: Option<(UiRect, f32, Rgba)>,
    pub(crate) page_color: Rgba,
}
