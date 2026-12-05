use glam::DVec3;

use crate::SymmetryAxisGuide;

#[derive(Clone, Debug, PartialEq)]
pub struct SymmetryGuideSet {
    pub center: DVec3,
    pub radius: f64,
    pub axes: Vec<SymmetryAxisGuide>,
    pub plane_normals: Vec<DVec3>,
    pub inversion_center: bool,
}
