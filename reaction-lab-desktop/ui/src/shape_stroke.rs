use crate::rgba::Rgba;

#[derive(Clone, Debug, PartialEq)]
pub struct ShapeStroke {
    pub color: Rgba,
    pub width: f32,
    pub dash: Vec<f32>,
    pub dash_offset: f32,
    pub round: bool,
}

impl ShapeStroke {
    pub fn new(color: Rgba, width: f32) -> Self {
        Self { color, width, dash: Vec::new(), dash_offset: 0.0, round: false }
    }

    pub fn dashed(mut self, dash: &[f32]) -> Self {
        self.dash = dash.to_vec();

        self
    }

    pub fn dash_offset(mut self, offset: f32) -> Self {
        self.dash_offset = offset;

        self
    }

    pub fn rounded(mut self) -> Self {
        self.round = true;

        self
    }
}
