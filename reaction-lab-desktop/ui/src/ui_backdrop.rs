use crate::rgba::Rgba;
use crate::ui_rect::UiRect;

#[derive(Clone, Copy, Debug)]
pub struct UiBackdrop {
    pub placement: UiRect,
    pub bench_background: Rgba,
}
