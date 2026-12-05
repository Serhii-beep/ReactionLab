use crate::participant_role::ParticipantRole;
use crate::reactant_consumption::ReactantConsumption;
use crate::reaction_summary::ReactionSummary;
use crate::substance_summary::SubstanceSummary;
use crate::workspace_item::WorkspaceItem;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ReactionOutcome {
    pub(crate) consumed: Vec<ReactantConsumption>,
    pub(crate) produced: Vec<WorkspaceItem>,
}

impl ReactionOutcome {
    pub(crate) fn product_ids_of(reaction: &ReactionSummary) -> Vec<String> {
        Self::coefficient_totals(reaction, ParticipantRole::Product).into_iter().map(|(id, _)| id).collect()
    }

    pub(crate) fn of(reaction: &ReactionSummary, products: &[SubstanceSummary]) -> Self {
        let produced = Self::coefficient_totals(reaction, ParticipantRole::Product)
            .into_iter()
            .filter_map(|(substance_id, count)| {
                products
                    .iter()
                    .find(|substance| substance.id == substance_id)
                    .map(|substance| WorkspaceItem { substance: substance.clone(), count })
            })
            .collect();
        let consumed = Self::coefficient_totals(reaction, ParticipantRole::Reactant)
            .into_iter()
            .map(|(substance_id, count)| ReactantConsumption { substance_id, count })
            .collect();

        Self { consumed, produced }
    }

    pub(crate) fn applied_to(&self, entries: &[WorkspaceItem]) -> Vec<WorkspaceItem> {
        let mut next = entries.to_vec();

        for consumption in &self.consumed {
            if let Some(index) = next.iter().position(|item| item.substance.id == consumption.substance_id) {
                if next[index].count > consumption.count {
                    next[index].count -= consumption.count;
                } else {
                    next.remove(index);
                }
            }
        }

        for portion in &self.produced {
            match next.iter_mut().find(|item| item.substance.id == portion.substance.id) {
                Some(item) => {
                    item.substance = portion.substance.clone();
                    item.count += portion.count;
                }
                None => next.push(portion.clone()),
            }
        }

        next
    }

    fn coefficient_totals(reaction: &ReactionSummary, role: ParticipantRole) -> Vec<(String, u32)> {
        let mut totals: Vec<(String, u32)> = Vec::new();

        for participant in reaction.participants_in(role) {
            match totals.iter_mut().find(|(substance_id, _)| *substance_id == participant.substance_id) {
                Some((_, total)) => *total += participant.coefficient,
                None => totals.push((participant.substance_id.clone(), participant.coefficient)),
            }
        }

        totals
    }
}
