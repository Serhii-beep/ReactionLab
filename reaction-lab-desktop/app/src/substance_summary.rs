use serde::Deserialize;

use crate::matter_state::MatterState;
use crate::substance_kind::SubstanceKind;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubstanceSummary {
    pub(crate) id: String,
    pub(crate) formula: String,
    pub(crate) name: String,
    pub(crate) kind: SubstanceKind,
    pub(crate) is_organic: bool,
    pub(crate) state_at_room_temperature: Option<MatterState>,
    pub(crate) weight_grams_per_mole: Option<f64>,
    pub(crate) category: Option<String>,
}
