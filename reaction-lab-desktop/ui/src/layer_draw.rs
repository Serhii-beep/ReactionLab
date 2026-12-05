use std::ops::Range;

#[derive(Clone, Debug, Default)]
pub(crate) struct LayerDraw {
    pub(crate) shadows: Range<u32>,
    pub(crate) rects: Range<u32>,
    pub(crate) icons: Range<u32>,
}
