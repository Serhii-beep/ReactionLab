use crate::drawing::Drawing;
use crate::ui_rect::UiRect;

#[derive(Clone, Debug)]
pub(crate) struct DrawingDraw {
    pub(crate) drawing: Drawing,
    pub(crate) rect: UiRect,
    pub(crate) clip: UiRect,
    pub(crate) opacity: f32,
    pub(crate) unit: f32,
}
