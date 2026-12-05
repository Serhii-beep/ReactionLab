use crate::path_step::PathStep;
use crate::rgba::Rgba;
use crate::shape_stroke::ShapeStroke;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawingShape {
    pub steps: Vec<PathStep>,
    pub fill: Option<Rgba>,
    pub stroke: Option<ShapeStroke>,
    pub clip: Option<Vec<PathStep>>,
}

impl DrawingShape {
    pub fn stroked(steps: Vec<PathStep>, stroke: ShapeStroke) -> Self {
        Self { steps, fill: None, stroke: Some(stroke), clip: None }
    }

    pub fn filled(steps: Vec<PathStep>, fill: Rgba) -> Self {
        Self { steps, fill: Some(fill), stroke: None, clip: None }
    }

    pub fn clipped(mut self, clip: Vec<PathStep>) -> Self {
        self.clip = Some(clip);

        self
    }
}
