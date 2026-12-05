use std::collections::HashMap;

use crate::element_summary::ElementSummary;
use crate::hill_formula::HillFormula;
use crate::lab_conditions::LabConditions;
use crate::matter_state::MatterState;
use crate::substance_detail::SubstanceDetail;
use crate::substance_summary::SubstanceSummary;

pub(crate) struct LabStates;

impl LabStates {
    const WATER: &str = "H2O";
    const TROUTON_ENTROPY_OVER_GAS_CONSTANT: f64 = 10.5;

    pub(crate) fn overrides(
        details: &HashMap<String, SubstanceDetail>,
        elements: &[ElementSummary],
        lab: LabConditions,
    ) -> HashMap<String, MatterState> {
        details
            .values()
            .filter_map(|detail| {
                let state = Self::state_of(detail, elements, lab)?;

                (Some(state) != detail.state_at_room_temperature).then(|| (detail.id.clone(), state))
            })
            .collect()
    }

    pub(crate) fn shown_state(
        substance: &SubstanceSummary,
        overrides: &HashMap<String, MatterState>,
    ) -> Option<MatterState> {
        overrides.get(&substance.id).copied().or(substance.state_at_room_temperature)
    }

    fn state_of(detail: &SubstanceDetail, elements: &[ElementSummary], lab: LabConditions) -> Option<MatterState> {
        let state = detail.state_at_room_temperature?;

        if !matches!(state, MatterState::Solid | MatterState::Liquid | MatterState::Gas) {
            return None;
        }

        if detail.formula == Self::WATER {
            return Some(if lab.kelvin < LabConditions::water_boiling_kelvin_at(lab.kilopascals) {
                MatterState::Liquid
            } else {
                MatterState::Gas
            });
        }

        let terms = HillFormula::terms(&detail.hill_formula);
        let [term] = terms.as_slice() else {
            return None;
        };
        let element = elements.iter().find(|element| element.symbol == term.symbol)?;
        let melting = element.melting_point_kelvin?;
        let boiling = element.boiling_point_kelvin?;

        if lab.kelvin < melting {
            return Some(MatterState::Solid);
        }

        let boiling_now = boiling
            / (1.0
                - (lab.kilopascals / LabConditions::STANDARD_KILOPASCALS).ln()
                    / Self::TROUTON_ENTROPY_OVER_GAS_CONSTANT);

        Some(if lab.kelvin < boiling_now { MatterState::Liquid } else { MatterState::Gas })
    }
}
