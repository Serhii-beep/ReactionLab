use reaction_lab_render::ReactionEnergetics;
use serde::Deserialize;

use crate::activation_source_name::ActivationSourceName;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnergeticsDescription {
    enthalpy_kilojoules_per_mole: Option<f64>,
    activation_kilojoules_per_mole: Option<f64>,
    flight_share: f64,
    activation_source: ActivationSourceName,
    in_water: bool,
}

impl From<EnergeticsDescription> for ReactionEnergetics {
    fn from(energetics: EnergeticsDescription) -> Self {
        Self {
            enthalpy_kilojoules_per_mole: energetics.enthalpy_kilojoules_per_mole,
            activation_kilojoules_per_mole: energetics.activation_kilojoules_per_mole,
            flight_share: energetics.flight_share,
            activation_source: energetics.activation_source.into(),
            in_water: energetics.in_water,
        }
    }
}
