use serde::Deserialize;

use crate::participant_role::ParticipantRole;
use crate::reaction_participant::ReactionParticipant;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReactionSummary {
    pub(crate) id: String,
    pub(crate) name: String,
    #[serde(rename = "type")]
    pub(crate) reaction_type: String,
    pub(crate) difficulty: f64,
    pub(crate) is_reversible: bool,
    pub(crate) enthalpy_kilojoules_per_mole: Option<f64>,
    pub(crate) activation_energy_kilojoules_per_mole: Option<f64>,
    pub(crate) effect_preset_key: Option<String>,
    pub(crate) animation_duration_milliseconds: Option<f64>,
    pub(crate) is_exothermic: Option<bool>,
    pub(crate) temperature_kelvin: Option<f64>,
    pub(crate) pressure_kilopascals: Option<f64>,
    pub(crate) catalyst: Option<String>,
    #[serde(default)]
    pub(crate) tags: Vec<String>,
    pub(crate) participants: Vec<ReactionParticipant>,
}

impl ReactionSummary {
    pub(crate) fn participants_in(&self, role: ParticipantRole) -> impl Iterator<Item = &ReactionParticipant> {
        self.participants.iter().filter(move |participant| participant.role == role)
    }
}
