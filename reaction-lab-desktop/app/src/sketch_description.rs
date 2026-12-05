use serde::Deserialize;

use crate::point_group_description::PointGroupDescription;
use crate::sketch_atom_description::SketchAtomDescription;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SketchDescription {
    pub(crate) atoms: Vec<SketchAtomDescription>,
    pub(crate) hill: Option<String>,
    pub(crate) charge: i32,
    pub(crate) grams_per_mole: Option<f64>,
    pub(crate) positions_angstroms: Option<Vec<f64>>,
    pub(crate) open_valence_owners: Option<Vec<usize>>,
    pub(crate) open_valence_positions_angstroms: Option<Vec<f64>>,
    pub(crate) geometry_error: Option<String>,
    pub(crate) point_group: Option<PointGroupDescription>,
}
