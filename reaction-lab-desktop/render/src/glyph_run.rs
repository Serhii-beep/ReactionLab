use std::ops::Range;

pub(crate) struct GlyphRun {
    pub(crate) instances: Range<u32>,
    pub(crate) halo: bool,
}
