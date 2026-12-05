use serde::Deserialize;

use crate::predicted_reaction::PredictedReaction;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct PredictionResult {
    pub(crate) reactions: Option<Vec<PredictedReaction>>,
    pub(crate) error: Option<String>,
}
