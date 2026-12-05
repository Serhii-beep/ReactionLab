use crate::glyph_quad::GlyphQuad;
use crate::label_glyph_layouts::LABEL_GLYPH_LAYOUTS;

pub(crate) struct LabelGlyphLayout {
    pub(crate) text: &'static str,
    pub(crate) glyphs: &'static [GlyphQuad],
}

impl LabelGlyphLayout {
    pub(crate) fn of(text: &str) -> Option<&'static Self> {
        LABEL_GLYPH_LAYOUTS.iter().find(|layout| layout.text == text)
    }
}
