use crate::ActivationSource;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReactionEnergetics {
    pub enthalpy_kilojoules_per_mole: Option<f64>,
    pub activation_kilojoules_per_mole: Option<f64>,
    pub flight_share: f64,
    pub activation_source: ActivationSource,
    pub in_water: bool,
}

impl ReactionEnergetics {
    pub(crate) fn shown_enthalpy(&self) -> Option<f64> {
        if self.in_water { None } else { self.enthalpy_kilojoules_per_mole }
    }
}
