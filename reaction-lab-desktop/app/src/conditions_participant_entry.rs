use serde::Serialize;

use crate::standard_state::StandardState;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConditionsParticipantEntry {
    pub(crate) formula: String,
    pub(crate) phase: StandardState,
    pub(crate) stoichiometric_number: i64,
    pub(crate) moles: f64,
}
