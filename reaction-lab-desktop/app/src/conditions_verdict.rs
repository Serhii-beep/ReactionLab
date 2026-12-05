use reaction_lab_render::ActivationSource;

use crate::conditions_fix::ConditionsFix;
use crate::conditions_fix_kind::ConditionsFixKind;
use crate::equilibrium_lean::EquilibriumLean;
use crate::lab_conditions::LabConditions;
use crate::reaction_conditions::ReactionConditions;
use crate::reaction_equilibrium::ReactionEquilibrium;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ConditionsVerdict {
    pub(crate) lean: Option<EquilibriumLean>,
    pub(crate) conversion: Option<f64>,
    pub(crate) log10_rate_factor: Option<f64>,
    pub(crate) boils: bool,
    pub(crate) driven_uphill_by: Option<ActivationSource>,
    pub(crate) blocks_run: bool,
    pub(crate) fix: Option<ConditionsFix>,
}

impl ConditionsVerdict {
    const COMPLETE_CONVERSION: f64 = 0.99;
    const BARELY_CONVERSION: f64 = 0.01;
    const SUGGESTION_STEP_CELSIUS: f64 = 25.0;

    pub(crate) fn of(
        conditions: &ReactionConditions,
        lab: LabConditions,
        in_water: bool,
        activation_source: ActivationSource,
    ) -> Self {
        let lean = conditions.equilibrium.as_ref().map(|equilibrium| {
            if equilibrium.conversion >= Self::COMPLETE_CONVERSION {
                EquilibriumLean::Complete
            } else if equilibrium.conversion <= Self::BARELY_CONVERSION {
                EquilibriumLean::Reactants
            } else {
                EquilibriumLean::Equilibrium
            }
        });
        let boils = in_water && lab.kelvin >= LabConditions::water_boiling_kelvin_at(lab.kilopascals);
        let driven_uphill_by = (lean == Some(EquilibriumLean::Reactants)
            && activation_source != ActivationSource::Heat)
            .then_some(activation_source);
        let thermally_blocked = lean == Some(EquilibriumLean::Reactants) && driven_uphill_by.is_none();

        Self {
            lean,
            conversion: conditions.equilibrium.as_ref().map(|equilibrium| equilibrium.conversion),
            log10_rate_factor: conditions.kinetics.as_ref().map(|kinetics| kinetics.log10_rate_factor),
            boils,
            driven_uphill_by,
            blocks_run: thermally_blocked || boils,
            fix: Self::fix_of(boils, conditions.equilibrium.as_ref().filter(|_| thermally_blocked), lab.kelvin),
        }
    }

    fn fix_of(boils: bool, blocked: Option<&ReactionEquilibrium>, kelvin: f64) -> Option<ConditionsFix> {
        if boils {
            return Some(ConditionsFix { kind: ConditionsFixKind::Standard, kelvin: LabConditions::STANDARD_KELVIN });
        }

        let half_conversion_kelvin = blocked?.half_conversion_kelvin?;
        let heats = half_conversion_kelvin > kelvin;
        let steps = (half_conversion_kelvin - LabConditions::KELVIN_AT_ZERO_CELSIUS) / Self::SUGGESTION_STEP_CELSIUS;

        Some(ConditionsFix {
            kind: if heats { ConditionsFixKind::Heat } else { ConditionsFixKind::Cool },
            kelvin: (if heats { steps.ceil() } else { steps.floor() }) * Self::SUGGESTION_STEP_CELSIUS
                + LabConditions::KELVIN_AT_ZERO_CELSIUS,
        })
    }
}
