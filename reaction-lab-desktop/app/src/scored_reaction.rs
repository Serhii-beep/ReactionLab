use crate::reaction_summary::ReactionSummary;
use crate::readiness::Readiness;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ScoredReaction {
    pub(crate) reaction: ReactionSummary,
    pub(crate) readiness: Readiness,
}
