use serde::Deserialize;

use crate::matter_state::MatterState;
use crate::participant_role::ParticipantRole;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReactionParticipant {
    pub(crate) substance_id: String,
    pub(crate) formula: String,
    pub(crate) name: String,
    pub(crate) role: ParticipantRole,
    pub(crate) coefficient: u32,
    pub(crate) state: Option<MatterState>,
}
