use reaction_lab_render::SymmetryGuideSet;
use serde::Deserialize;

use crate::axis_guide_description::AxisGuideDescription;
use crate::point_description::PointDescription;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SymmetryGuidesDescription {
    center: PointDescription,
    radius: f64,
    axes: Vec<AxisGuideDescription>,
    plane_normals: Vec<PointDescription>,
    inversion_center: bool,
}

impl From<SymmetryGuidesDescription> for SymmetryGuideSet {
    fn from(guides: SymmetryGuidesDescription) -> Self {
        Self {
            center: guides.center.into(),
            radius: guides.radius,
            axes: guides.axes.into_iter().map(Into::into).collect(),
            plane_normals: guides.plane_normals.into_iter().map(Into::into).collect(),
            inversion_center: guides.inversion_center,
        }
    }
}
