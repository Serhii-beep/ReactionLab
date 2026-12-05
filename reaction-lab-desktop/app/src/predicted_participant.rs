use serde::Deserialize;

use crate::standard_state::StandardState;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct PredictedParticipant {
    pub(crate) formula: String,
    pub(crate) coefficient: u32,
    pub(crate) phase: Option<StandardState>,
}
