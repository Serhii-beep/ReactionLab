use crate::conditions_reaction_entry::ConditionsReactionEntry;
use crate::lab_conditions::LabConditions;
use crate::reaction_summary::ReactionSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VerdictRequest {
    pub(crate) lab: LabConditions,
    pub(crate) reactions: Vec<ReactionSummary>,
    pub(crate) described_ids: Vec<String>,
    pub(crate) entries: Vec<ConditionsReactionEntry>,
}
