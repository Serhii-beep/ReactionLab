use crate::workspace_item::WorkspaceItem;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BenchChange {
    Added { name: String, count: u32 },
    Removed { name: String, count: u32 },
    Cleared,
    Changed { size: usize },
}

impl BenchChange {
    pub(crate) fn between(before: &[WorkspaceItem], after: &[WorkspaceItem]) -> Option<Self> {
        if after.is_empty() {
            return (!before.is_empty()).then_some(Self::Cleared);
        }

        let count_in = |items: &[WorkspaceItem], id: &str| {
            items.iter().find(|item| item.substance.id == id).map_or(0, |item| item.count)
        };
        let mut ids: Vec<&str> = Vec::new();

        for item in before.iter().chain(after) {
            if !ids.contains(&item.substance.id.as_str()) {
                ids.push(&item.substance.id);
            }
        }

        let changed: Vec<&str> = ids.into_iter().filter(|id| count_in(before, id) != count_in(after, id)).collect();

        match changed.as_slice() {
            [] => None,
            [id] => {
                let count = count_in(after, id);
                let name = after
                    .iter()
                    .chain(before)
                    .find(|item| item.substance.id == *id)
                    .map(|item| item.substance.name.clone())
                    .unwrap_or_default();

                Some(if count > count_in(before, id) {
                    Self::Added { name, count }
                } else {
                    Self::Removed { name, count }
                })
            }
            _ => Some(Self::Changed { size: after.len() }),
        }
    }
}
