use reaction_lab_render::ReactionEnergetics;

use crate::effect_preset::EffectPreset;
use crate::matter_state::MatterState;
use crate::participant_role::ParticipantRole;
use crate::reaction_participant::ReactionParticipant;
use crate::reaction_summary::ReactionSummary;

pub(crate) struct ReactionEnergeticsOf;

impl ReactionEnergeticsOf {
    const WATER: &str = "H2O";

    pub(crate) fn reaction(reaction: &ReactionSummary) -> ReactionEnergetics {
        ReactionEnergetics {
            enthalpy_kilojoules_per_mole: reaction.enthalpy_kilojoules_per_mole,
            activation_kilojoules_per_mole: reaction.activation_energy_kilojoules_per_mole,
            flight_share: EffectPreset::flight_share_of(reaction),
            activation_source: EffectPreset::activation_source_of(reaction),
            in_water: reaction.participants_in(ParticipantRole::Reactant).any(Self::is_water_borne),
        }
    }

    pub(crate) fn is_water_borne(participant: &ReactionParticipant) -> bool {
        participant.state == Some(MatterState::Aqueous)
            || (participant.formula == Self::WATER && participant.state == Some(MatterState::Liquid))
    }
}
