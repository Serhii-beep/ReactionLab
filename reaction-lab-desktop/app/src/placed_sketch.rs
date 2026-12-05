use reaction_lab_render::glam::DVec3;

use crate::molecule_sketch::MoleculeSketch;
use crate::placed_point_group::PlacedPointGroup;
use crate::sketch_description::SketchDescription;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlacedSketch {
    pub(crate) sketch: MoleculeSketch,
    pub(crate) description: SketchDescription,
    pub(crate) positions: Vec<DVec3>,
    pub(crate) open_valence_positions: Vec<DVec3>,
    pub(crate) open_valence_owners: Vec<usize>,
    pub(crate) point_group: Option<PlacedPointGroup>,
}
