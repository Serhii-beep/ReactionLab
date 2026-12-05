use reaction_lab_render::glam::DVec3;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GeometryAtom {
    pub(crate) symbol: &'static str,
    pub(crate) position: DVec3,
}
