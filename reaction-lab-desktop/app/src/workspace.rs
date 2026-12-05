use std::collections::HashMap;

use crate::reaction_outcome::ReactionOutcome;
use crate::substance_summary::SubstanceSummary;
use crate::undo_history::UndoHistory;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct Workspace {
    history: UndoHistory<Vec<WorkspaceItem>>,
}

impl Workspace {
    pub(crate) fn new() -> Self {
        Self { history: UndoHistory::new(Vec::new()) }
    }

    pub(crate) fn entries(&self) -> &[WorkspaceItem] {
        self.history.present()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries().is_empty()
    }

    pub(crate) fn count_of(&self, substance_id: &str) -> u32 {
        self.entries().iter().find(|item| item.substance.id == substance_id).map_or(0, |item| item.count)
    }

    pub(crate) fn counts(&self) -> HashMap<String, u32> {
        self.entries().iter().map(|item| (item.substance.id.clone(), item.count)).collect()
    }

    pub(crate) fn substance_ids(&self) -> Vec<String> {
        self.entries().iter().map(|item| item.substance.id.clone()).collect()
    }

    pub(crate) fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub(crate) fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub(crate) fn add(&mut self, substance: SubstanceSummary) {
        self.add_portions(vec![WorkspaceItem { substance, count: 1 }]);
    }

    pub(crate) fn add_portions(&mut self, portions: Vec<WorkspaceItem>) {
        if portions.is_empty() {
            return;
        }

        let mut next = self.entries().to_vec();

        for portion in portions {
            match next.iter_mut().find(|item| item.substance.id == portion.substance.id) {
                Some(item) => {
                    item.substance = portion.substance;
                    item.count += portion.count;
                }
                None => next.push(portion),
            }
        }

        self.history.commit(next);
    }

    pub(crate) fn remove_one(&mut self, substance_id: &str) {
        let mut next = self.entries().to_vec();

        if let Some(index) = next.iter().position(|item| item.substance.id == substance_id) {
            if next[index].count > 1 {
                next[index].count -= 1;
            } else {
                next.remove(index);
            }

            self.history.commit(next);
        }
    }

    pub(crate) fn apply_outcome(&mut self, outcome: &ReactionOutcome) {
        let next = outcome.applied_to(self.entries());

        self.history.commit(next);
    }

    pub(crate) fn clear(&mut self) {
        self.history.commit(Vec::new());
    }

    pub(crate) fn undo(&mut self) {
        self.history.undo();
    }

    pub(crate) fn redo(&mut self) {
        self.history.redo();
    }
}
