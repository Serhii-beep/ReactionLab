use serde::Serialize;

use crate::conditions_participant_entry::ConditionsParticipantEntry;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConditionsReactionEntry {
    pub(crate) participants: Vec<ConditionsParticipantEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) activation_energy_kilojoules_per_mole: Option<f64>,
}
