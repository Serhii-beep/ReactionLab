use std::time::{Duration, Instant};

use crate::select_action::SelectAction;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SelectMenu {
    pub(crate) open: bool,
    pub(crate) active: Option<usize>,
    typed: String,
    typed_at: Option<Instant>,
}

impl SelectMenu {
    const TYPEAHEAD_MILLISECONDS: u64 = 500;

    pub(crate) fn act(&mut self, action: SelectAction, labels: &[String], selected: Option<usize>) -> Option<usize> {
        let count = labels.len();

        match action {
            SelectAction::Toggle if self.open => self.close(),
            SelectAction::Toggle => self.open_at(selected, count),
            SelectAction::Step(direction) if self.open => self.active = Self::next(self.active, direction, count),
            SelectAction::First if self.open => self.active = (count > 0).then_some(0),
            SelectAction::Last if self.open => self.active = count.checked_sub(1),
            SelectAction::Step(_) | SelectAction::First | SelectAction::Last => self.open_at(selected, count),
            SelectAction::Commit if self.open => {
                let picked = self.active.filter(|index| *index < count);

                if picked.is_some() {
                    self.close();
                }

                return picked;
            }
            SelectAction::Commit => self.open_at(selected, count),
            SelectAction::Close => self.close(),
            SelectAction::Hover(index) => self.active = Some(index),
            SelectAction::Pick(index) => {
                self.close();

                return (index < count).then_some(index);
            }
            SelectAction::Type(character) => self.type_ahead(character, labels, selected),
        }

        None
    }

    fn open_at(&mut self, selected: Option<usize>, count: usize) {
        self.open = true;
        self.active = selected.filter(|index| *index < count).or((count > 0).then_some(0));
    }

    fn close(&mut self) {
        self.open = false;
        self.active = None;
    }

    fn type_ahead(&mut self, character: char, labels: &[String], selected: Option<usize>) {
        let now = Instant::now();

        if self.typed_at.is_none_or(|at| now.duration_since(at) > Duration::from_millis(Self::TYPEAHEAD_MILLISECONDS)) {
            self.typed.clear();
        }

        self.typed.push(character);
        self.typed_at = Some(now);

        let needle = self.typed.to_lowercase();
        let count = labels.len();
        let from = self.active.map_or(-1, |index| index as isize);
        let offset = if self.typed.chars().count() > 1 { 0 } else { 1 };
        let found = (offset..count as isize + offset)
            .map(|step| (from + step).rem_euclid(count.max(1) as isize) as usize)
            .find(|index| labels.get(*index).is_some_and(|label| label.to_lowercase().starts_with(&needle)));

        if let Some(index) = found {
            if !self.open {
                self.open_at(selected, count);
            }

            self.active = Some(index);
        }
    }

    fn next(active: Option<usize>, direction: isize, count: usize) -> Option<usize> {
        if count == 0 {
            return None;
        }

        let start = match active {
            Some(index) => index as isize,
            None if direction > 0 => -1,
            None => count as isize,
        };

        Some((start + direction).rem_euclid(count as isize) as usize)
    }
}
