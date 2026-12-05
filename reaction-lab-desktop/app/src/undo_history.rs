#[derive(Clone, Debug)]
pub(crate) struct UndoHistory<State> {
    past: Vec<State>,
    present: State,
    future: Vec<State>,
}

impl<State: Clone + PartialEq> UndoHistory<State> {
    const LIMIT: usize = 50;

    pub(crate) fn new(present: State) -> Self {
        Self { past: Vec::new(), present, future: Vec::new() }
    }

    pub(crate) fn present(&self) -> &State {
        &self.present
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub(crate) fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub(crate) fn commit(&mut self, next: State) {
        if next == self.present {
            return;
        }

        self.past.push(std::mem::replace(&mut self.present, next));

        if self.past.len() > Self::LIMIT {
            self.past.remove(0);
        }

        self.future.clear();
    }

    pub(crate) fn undo(&mut self) {
        if let Some(previous) = self.past.pop() {
            self.future.insert(0, std::mem::replace(&mut self.present, previous));
        }
    }

    pub(crate) fn redo(&mut self) {
        if !self.future.is_empty() {
            let next = self.future.remove(0);

            self.past.push(std::mem::replace(&mut self.present, next));
        }
    }
}
