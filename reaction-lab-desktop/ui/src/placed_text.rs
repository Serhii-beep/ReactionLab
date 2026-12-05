use crate::rgba::Rgba;
use crate::ui_rect::UiRect;

#[derive(Clone, Copy, Debug)]
pub(crate) struct PlacedText {
    pub(crate) left: f32,
    pub(crate) top: f32,
    pub(crate) unit: f32,
    pub(crate) color: Rgba,
    pub(crate) opacity: f32,
    pub(crate) clip: UiRect,
}
