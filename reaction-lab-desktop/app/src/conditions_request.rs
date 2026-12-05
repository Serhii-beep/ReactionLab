use serde::Serialize;

use crate::conditions_reaction_entry::ConditionsReactionEntry;

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConditionsRequest {
    pub(crate) kelvin: f64,
    pub(crate) kilopascals: f64,
    pub(crate) reactions: Vec<ConditionsReactionEntry>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) include_curves: bool,
}
