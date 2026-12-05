use serde::Deserialize;

use crate::predicted_participant::PredictedParticipant;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PredictedReaction {
    pub(crate) reactants: Vec<PredictedParticipant>,
    pub(crate) products: Vec<PredictedParticipant>,
    pub(crate) rule: String,
    pub(crate) confidence: f64,
    pub(crate) minimum_kelvin: Option<f64>,
    pub(crate) enthalpy_kilojoules_per_mole: Option<f64>,
    pub(crate) activation_energy_kilojoules_per_mole: Option<f64>,
}
