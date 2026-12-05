use serde::Deserialize;

use crate::conditions_curve::ConditionsCurve;
use crate::reaction_equilibrium::ReactionEquilibrium;
use crate::reaction_kinetics::ReactionKinetics;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReactionConditions {
    pub(crate) kinetics: Option<ReactionKinetics>,
    pub(crate) equilibrium: Option<ReactionEquilibrium>,
    pub(crate) curve: Option<ConditionsCurve>,
    #[serde(default)]
    pub(crate) species_without_entropy: Vec<String>,
}
