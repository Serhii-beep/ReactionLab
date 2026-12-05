use serde::Deserialize;

use crate::valence_status::ValenceStatus;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SketchAtomDescription {
    pub(crate) formal_charge: i32,
    pub(crate) formal_charge_inferred: bool,
    pub(crate) lone_pairs: u32,
    pub(crate) open_valence: u32,
    pub(crate) status: ValenceStatus,
}

impl SketchAtomDescription {
    pub(crate) fn unchecked() -> Self {
        Self {
            formal_charge: 0,
            formal_charge_inferred: false,
            lone_pairs: 0,
            open_valence: 0,
            status: ValenceStatus::Unchecked,
        }
    }
}
