#[derive(Clone, Debug, Default)]
pub(crate) struct FieldState {
    pub(crate) caret: usize,
    pub(crate) anchor: usize,
    pub(crate) preedit: Option<String>,
    pub(crate) scroll: f32,
    pub(crate) history: Vec<(String, usize)>,
}

impl FieldState {
    pub(crate) fn clamped_to(&mut self, value: &str) {
        self.caret = Self::boundary_at_or_before(value, self.caret);
        self.anchor = Self::boundary_at_or_before(value, self.anchor);
    }

    pub(crate) fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    pub(crate) fn has_selection(&self) -> bool {
        self.caret != self.anchor
    }

    fn boundary_at_or_before(value: &str, index: usize) -> usize {
        let mut index = index.min(value.len());

        while !value.is_char_boundary(index) {
            index -= 1;
        }

        index
    }
}
