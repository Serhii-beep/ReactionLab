use crate::text_alignment::TextAlignment;
use crate::text_span::TextSpan;
use crate::text_style::TextStyle;

#[derive(Clone, Debug, PartialEq)]
pub struct TextBlock {
    pub spans: Vec<TextSpan>,
    pub alignment: TextAlignment,
    pub wraps: bool,
    pub ellipsis: bool,
}

impl TextBlock {
    pub fn plain(text: impl Into<String>, style: TextStyle) -> Self {
        Self { spans: vec![TextSpan::new(text, style)], alignment: TextAlignment::Start, wraps: true, ellipsis: false }
    }

    pub fn spans(spans: Vec<TextSpan>) -> Self {
        Self { spans, alignment: TextAlignment::Start, wraps: true, ellipsis: false }
    }

    pub fn aligned(mut self, alignment: TextAlignment) -> Self {
        self.alignment = alignment;

        self
    }

    pub fn single_line(mut self) -> Self {
        self.wraps = false;

        self
    }

    pub fn ellipsized(mut self) -> Self {
        self.wraps = false;
        self.ellipsis = true;

        self
    }

    pub fn line_height(&self) -> f32 {
        self.spans.iter().map(|span| span.style.line_height).fold(0.0, f32::max)
    }

    pub fn first_style(&self) -> Option<&TextStyle> {
        self.spans.first().map(|span| &span.style)
    }
}
