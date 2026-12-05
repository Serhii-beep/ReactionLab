use serde::Deserialize;

use crate::reaction_conditions::ReactionConditions;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConditionsResult {
    pub(crate) thermal_energy_kilojoules_per_mole: f64,
    pub(crate) reactions: Vec<ReactionConditions>,
}
