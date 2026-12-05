use serde::Deserialize;

use crate::mirror_plane_description::MirrorPlaneDescription;
use crate::rotation_axis_description::RotationAxisDescription;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PointGroupDescription {
    pub(crate) schoenflies: String,
    pub(crate) center_angstroms: Vec<f64>,
    pub(crate) rotation_axes: Vec<RotationAxisDescription>,
    pub(crate) mirror_planes: Vec<MirrorPlaneDescription>,
    pub(crate) has_inversion_center: bool,
}
