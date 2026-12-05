use reaction_lab_render::ActivationSource;

use crate::energy_tone::EnergyTone;
use crate::reaction_energetics_of::ReactionEnergeticsOf;
use crate::reaction_summary::ReactionSummary;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EnergyVerdict {
    pub(crate) message_key: &'static str,
    pub(crate) tone: EnergyTone,
    pub(crate) kilojoules_per_mole: Option<f64>,
    pub(crate) heat_driven: bool,
}

impl EnergyVerdict {
    pub(crate) fn of(reaction: &ReactionSummary) -> Self {
        let Some(enthalpy) = reaction.enthalpy_kilojoules_per_mole else {
            return Self {
                message_key: "noEnthalpy",
                tone: EnergyTone::Unmeasured,
                kilojoules_per_mole: None,
                heat_driven: true,
            };
        };
        let source = ReactionEnergeticsOf::reaction(reaction).activation_source;
        let heat_driven = source == ActivationSource::Heat;

        if enthalpy < 0.0 {
            return Self {
                message_key: "releases",
                tone: EnergyTone::Exothermic,
                kilojoules_per_mole: Some(-enthalpy),
                heat_driven,
            };
        }

        Self {
            message_key: match source {
                ActivationSource::Heat => "absorbs",
                ActivationSource::Current => "absorbsFromCurrent",
                ActivationSource::Light => "absorbsFromLight",
            },
            tone: EnergyTone::Endothermic,
            kilojoules_per_mole: Some(enthalpy),
            heat_driven,
        }
    }
}
