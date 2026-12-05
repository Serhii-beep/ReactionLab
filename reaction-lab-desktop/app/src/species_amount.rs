use crate::reaction_participant::ReactionParticipant;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpeciesAmount {
    pub(crate) participant: ReactionParticipant,
    pub(crate) now: f64,
    pub(crate) at_equilibrium: f64,
    pub(crate) now_share: f32,
    pub(crate) equilibrium_share: f32,
}
