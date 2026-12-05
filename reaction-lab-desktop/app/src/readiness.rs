use std::collections::HashMap;

use crate::missing_reactant::MissingReactant;
use crate::participant_role::ParticipantRole;
use crate::reaction_summary::ReactionSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Readiness {
    pub(crate) runnable: bool,
    pub(crate) missing: Vec<MissingReactant>,
}

impl Readiness {
    pub(crate) fn of(reaction: &ReactionSummary, counts_by_substance_id: &HashMap<String, u32>) -> Self {
        let mut required: Vec<MissingReactant> = Vec::new();

        for participant in reaction.participants_in(ParticipantRole::Reactant) {
            match required.iter_mut().find(|reactant| reactant.substance_id == participant.substance_id) {
                Some(reactant) => reactant.required += participant.coefficient,
                None => required.push(MissingReactant {
                    substance_id: participant.substance_id.clone(),
                    formula: participant.formula.clone(),
                    name: participant.name.clone(),
                    required: participant.coefficient,
                    available: 0,
                }),
            }
        }

        if required.is_empty() {
            return Self { runnable: false, missing: Vec::new() };
        }

        let missing: Vec<MissingReactant> = required
            .into_iter()
            .map(|reactant| MissingReactant {
                available: counts_by_substance_id.get(&reactant.substance_id).copied().unwrap_or(0),
                ..reactant
            })
            .filter(|reactant| reactant.available < reactant.required)
            .collect();

        Self { runnable: missing.is_empty(), missing }
    }
}
