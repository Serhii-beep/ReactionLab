use crate::font_library::FontLibrary;
use crate::mask_atlas::MaskAtlas;

pub(crate) struct TextMasks<'a> {
    pub(crate) atlas: &'a mut MaskAtlas,
    pub(crate) fonts: &'a mut FontLibrary,
    pub(crate) queue: &'a wgpu::Queue,
}
