use crate::reaction_conditions::ReactionConditions;
use crate::reaction_summary::ReactionSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FocusedConditions {
    pub(crate) reaction: ReactionSummary,
    pub(crate) conditions: ReactionConditions,
    pub(crate) thermal_energy_kilojoules_per_mole: f64,
    pub(crate) kelvin: f64,
    pub(crate) kilopascals: f64,
    pub(crate) moles_now: Vec<f64>,
}
