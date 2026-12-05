use crate::conditions_reaction_entry::ConditionsReactionEntry;
use crate::lab_conditions::LabConditions;
use crate::reaction_summary::ReactionSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FocusRequest {
    pub(crate) lab: LabConditions,
    pub(crate) reaction: ReactionSummary,
    pub(crate) entry: ConditionsReactionEntry,
}
