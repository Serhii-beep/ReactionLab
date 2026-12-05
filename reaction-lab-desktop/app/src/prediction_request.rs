use std::collections::BTreeMap;

use serde::Serialize;

use crate::standard_state::StandardState;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PredictionRequest {
    pub(crate) formulas: Vec<String>,
    pub(crate) standard_states: BTreeMap<String, StandardState>,
}
