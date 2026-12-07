use reaction_lab_render::SymmetryAxisGuide;
use serde::Deserialize;

use crate::point_description::PointDescription;

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct AxisGuideDescription {
    direction: PointDescription,
    order: u32,
}

impl From<AxisGuideDescription> for SymmetryAxisGuide {
    fn from(axis: AxisGuideDescription) -> Self {
        Self { direction: axis.direction.into(), order: axis.order }
    }
}
