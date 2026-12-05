use crate::conditions_participant_entry::ConditionsParticipantEntry;
use crate::conditions_reaction_entry::ConditionsReactionEntry;
use crate::matter_state::MatterState;
use crate::participant_role::ParticipantRole;
use crate::reaction_participant::ReactionParticipant;
use crate::reaction_summary::ReactionSummary;
use crate::standard_state::StandardState;

pub(crate) struct ConditionsEntries;

impl ConditionsEntries {
    pub(crate) fn of(
        reaction: &ReactionSummary,
        moles_of: impl Fn(&ReactionParticipant) -> f64,
    ) -> Option<ConditionsReactionEntry> {
        let participants = reaction
            .participants
            .iter()
            .map(|participant| {
                Some(ConditionsParticipantEntry {
                    formula: participant.formula.clone(),
                    phase: participant.state.and_then(StandardState::of)?,
                    stoichiometric_number: if participant.role == ParticipantRole::Reactant {
                        -i64::from(participant.coefficient)
                    } else {
                        i64::from(participant.coefficient)
                    },
                    moles: moles_of(participant),
                })
            })
            .collect::<Option<Vec<_>>>()?;

        Some(ConditionsReactionEntry {
            participants,
            activation_energy_kilojoules_per_mole: reaction.activation_energy_kilojoules_per_mole,
        })
    }

    pub(crate) fn stoichiometric_moles_of(participant: &ReactionParticipant) -> f64 {
        if participant.role == ParticipantRole::Reactant { f64::from(participant.coefficient) } else { 0.0 }
    }

    pub(crate) fn in_water(reaction: &ReactionSummary) -> bool {
        reaction.participants.iter().any(|participant| participant.state == Some(MatterState::Aqueous))
    }
}
