use crate::reaction_phase_name::ReactionPhaseName;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ReactionPhase {
    pub(crate) name: ReactionPhaseName,
    pub(crate) start_seconds: f64,
    pub(crate) end_seconds: f64,
}
