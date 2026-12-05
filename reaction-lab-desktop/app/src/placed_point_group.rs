use reaction_lab_render::glam::DVec3;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlacedPointGroup {
    pub(crate) schoenflies: String,
    pub(crate) center: DVec3,
    pub(crate) axes: Vec<(DVec3, u32)>,
    pub(crate) plane_normals: Vec<DVec3>,
    pub(crate) inversion_center: bool,
}
