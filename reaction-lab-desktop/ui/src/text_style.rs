use crate::baseline_shift::BaselineShift;
use crate::font_family::FontFamily;
use crate::rgba::Rgba;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    pub family: FontFamily,
    pub size: f32,
    pub weight: u16,
    pub line_height: f32,
    pub color: Option<Rgba>,
    pub letter_spacing: f32,
    pub tabular_numbers: bool,
    pub baseline: BaselineShift,
}

impl TextStyle {
    pub const fn new(size: f32, line_height: f32) -> Self {
        Self {
            family: FontFamily::Sans,
            size,
            weight: 400,
            line_height,
            color: None,
            letter_spacing: 0.0,
            tabular_numbers: false,
            baseline: BaselineShift::Normal,
        }
    }

    pub const fn weight(mut self, weight: u16) -> Self {
        self.weight = weight;

        self
    }

    pub const fn mono(mut self) -> Self {
        self.family = FontFamily::Mono;

        self
    }

    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);

        self
    }

    pub const fn letter_spacing(mut self, spacing: f32) -> Self {
        self.letter_spacing = spacing;

        self
    }

    pub const fn tabular(mut self) -> Self {
        self.tabular_numbers = true;

        self
    }

    pub const fn baseline(mut self, baseline: BaselineShift) -> Self {
        self.baseline = baseline;

        self
    }

    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;

        self
    }
}
