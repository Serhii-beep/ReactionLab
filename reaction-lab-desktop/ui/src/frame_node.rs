use crate::paint::Paint;
use crate::rgba::Rgba;
use crate::ui_rect::UiRect;

pub(crate) struct FrameNode {
    pub(crate) rect: UiRect,
    pub(crate) content_rect: UiRect,
    pub(crate) clip: UiRect,
    pub(crate) scale: f32,
    pub(crate) translate: (f32, f32),
    pub(crate) opacity: f32,
    pub(crate) paint: Paint,
    pub(crate) color: Rgba,
    pub(crate) visible: bool,
    pub(crate) focused: bool,
}
