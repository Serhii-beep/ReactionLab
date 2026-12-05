use serde::Deserialize;

use crate::standard_state::StandardState;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReactionEquilibrium {
    pub(crate) enthalpy_kilojoules_per_mole: f64,
    pub(crate) entropy_joules_per_mole_kelvin: f64,
    pub(crate) gibbs_kilojoules_per_mole: f64,
    pub(crate) log10_equilibrium_constant: f64,
    pub(crate) crossover_kelvin: Option<f64>,
    pub(crate) phases: Vec<StandardState>,
    pub(crate) conversion: f64,
    pub(crate) moles_at_equilibrium: Vec<f64>,
    pub(crate) half_conversion_kelvin: Option<f64>,
}
