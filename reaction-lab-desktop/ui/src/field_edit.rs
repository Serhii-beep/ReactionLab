use crate::field_state::FieldState;

pub(crate) struct FieldEdit;

impl FieldEdit {
    pub(crate) fn insert(value: &str, state: &mut FieldState, inserted: &str) -> String {
        let (start, end) = state.selection();
        let mut edited = String::with_capacity(value.len() + inserted.len());

        Self::remember(value, state);
        edited.push_str(&value[..start]);
        edited.push_str(inserted);
        edited.push_str(&value[end..]);
        state.caret = start + inserted.len();
        state.anchor = state.caret;

        edited
    }

    pub(crate) fn delete_backward(value: &str, state: &mut FieldState, by_word: bool) -> Option<String> {
        if !state.has_selection() {
            if state.caret == 0 {
                return None;
            }

            state.anchor = if by_word {
                Self::word_start_before(value, state.caret)
            } else {
                Self::previous_char(value, state.caret)
            };
        }

        Some(Self::insert(value, state, ""))
    }

    pub(crate) fn delete_forward(value: &str, state: &mut FieldState, by_word: bool) -> Option<String> {
        if !state.has_selection() {
            if state.caret >= value.len() {
                return None;
            }

            state.anchor =
                if by_word { Self::word_end_after(value, state.caret) } else { Self::next_char(value, state.caret) };
        }

        Some(Self::insert(value, state, ""))
    }

    pub(crate) fn move_caret(value: &str, state: &mut FieldState, forward: bool, by_word: bool, extend: bool) {
        let target = match (forward, by_word, state.has_selection() && !extend) {
            (true, _, true) => state.selection().1,
            (false, _, true) => state.selection().0,
            (true, true, false) => Self::word_end_after(value, state.caret),
            (true, false, false) => Self::next_char(value, state.caret),
            (false, true, false) => Self::word_start_before(value, state.caret),
            (false, false, false) => Self::previous_char(value, state.caret),
        };

        state.caret = target;

        if !extend {
            state.anchor = target;
        }
    }

    pub(crate) fn move_to_edge(value: &str, state: &mut FieldState, end: bool, extend: bool) {
        state.caret = if end { value.len() } else { 0 };

        if !extend {
            state.anchor = state.caret;
        }
    }

    pub(crate) fn select_all(value: &str, state: &mut FieldState) {
        state.anchor = 0;
        state.caret = value.len();
    }

    pub(crate) fn select_word_at(value: &str, state: &mut FieldState, index: usize) {
        state.anchor = Self::word_start_before(value, Self::next_char(value, index).min(value.len()));
        state.caret = Self::word_end_after(value, state.anchor);
    }

    pub(crate) fn undo(state: &mut FieldState) -> Option<String> {
        let (value, caret) = state.history.pop()?;

        state.caret = caret;
        state.anchor = caret;

        Some(value)
    }

    fn remember(value: &str, state: &mut FieldState) {
        const KEPT_EDITS: usize = 100;

        state.history.push((value.to_string(), state.caret));

        if state.history.len() > KEPT_EDITS {
            state.history.remove(0);
        }
    }

    fn previous_char(value: &str, index: usize) -> usize {
        value[..index].char_indices().next_back().map_or(0, |(position, _)| position)
    }

    fn next_char(value: &str, index: usize) -> usize {
        value[index..].chars().next().map_or(value.len(), |character| index + character.len_utf8())
    }

    fn word_start_before(value: &str, index: usize) -> usize {
        let before = &value[..index];
        let trimmed = before.trim_end_matches(|character: char| !character.is_alphanumeric());

        trimmed
            .char_indices()
            .rev()
            .find(|(_, character)| !character.is_alphanumeric())
            .map_or(0, |(position, character)| position + character.len_utf8())
    }

    fn word_end_after(value: &str, index: usize) -> usize {
        let after = &value[index..];
        let skipped = after.len() - after.trim_start_matches(|character: char| !character.is_alphanumeric()).len();
        let word = &after[skipped..];

        index + skipped + word.find(|character: char| !character.is_alphanumeric()).unwrap_or(word.len())
    }
}
