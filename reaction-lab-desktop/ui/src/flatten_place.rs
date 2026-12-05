use crate::element_key::ElementKey;
use crate::ui_rect::UiRect;

#[derive(Clone, Copy, Debug)]
pub(crate) struct FlattenPlace {
    pub(crate) parent: Option<usize>,
    pub(crate) origin: (f32, f32),
    pub(crate) clip: UiRect,
    pub(crate) identity: ElementKey,
    pub(crate) layer: usize,
}
