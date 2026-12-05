use std::ops::Range;

use crate::drawing_key::DrawingKey;

#[derive(Clone, Debug, Default)]
pub(crate) struct LayerDraw {
    pub(crate) shadows: Range<u32>,
    pub(crate) rects: Range<u32>,
    pub(crate) icons: Range<u32>,
    pub(crate) drawings: Vec<(u32, DrawingKey)>,
}
