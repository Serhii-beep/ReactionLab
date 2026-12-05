use crate::keyed_selection::KeyedSelection;
use crate::molecule_sketch::MoleculeSketch;
use crate::sketch_revision::SketchRevision;
use crate::sketch_selection::SketchSelection;
use crate::undo_history::UndoHistory;

pub(crate) struct SketchEditor {
    history: UndoHistory<SketchRevision>,
    requested_selection: Option<KeyedSelection>,
    anchor_key: Option<u64>,
    next_key: u64,
    lineages: u64,
    pub(crate) bond_order: u8,
}

impl SketchEditor {
    pub(crate) fn new() -> Self {
        Self {
            history: UndoHistory::new(SketchRevision { sketch: MoleculeSketch::default(), lineage: 0 }),
            requested_selection: None,
            anchor_key: None,
            next_key: 0,
            lineages: 0,
            bond_order: 1,
        }
    }

    pub(crate) fn sketch(&self) -> &MoleculeSketch {
        &self.history.present().sketch
    }

    pub(crate) fn lineage(&self) -> u64 {
        self.history.present().lineage
    }

    pub(crate) fn selection(&self) -> Option<SketchSelection> {
        self.requested_selection.and_then(|selection| selection.resolved(self.sketch()))
    }

    pub(crate) fn selected_atom(&self) -> Option<usize> {
        match self.selection() {
            Some(SketchSelection::Atom(atom)) => Some(atom),
            _ => None,
        }
    }

    pub(crate) fn connecting_from(&self) -> Option<usize> {
        self.anchor_key.and_then(|key| self.sketch().index_of_key(key))
    }

    pub(crate) fn connecting(&self) -> bool {
        self.connecting_from().is_some()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.sketch().atoms.is_empty()
    }

    pub(crate) fn connected(&self) -> bool {
        self.sketch().is_connected()
    }

    pub(crate) fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub(crate) fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub(crate) fn add(&mut self, symbol: &str) {
        let next = self.sketch().with_atom(symbol, self.selected_atom(), self.bond_order, self.next_key);
        let selection = SketchSelection::Atom(self.sketch().atoms.len());

        self.apply(next, Some(selection));
    }

    pub(crate) fn attach_to(&mut self, owner: usize, symbol: &str) {
        let next = self.sketch().with_atom(symbol, Some(owner), self.bond_order, self.next_key);
        let selection = SketchSelection::Atom(self.sketch().atoms.len());

        self.apply(next, Some(selection));
    }

    pub(crate) fn pick_atom(&mut self, atom: usize, additive: bool) {
        let anchor = self.connecting_from().or(if additive { self.selected_atom() } else { None });

        if let Some(anchor) = anchor.filter(|anchor| *anchor != atom) {
            self.bond(anchor, atom);
        } else if anchor == Some(atom) && self.connecting() {
            self.stop_connecting();
        } else {
            let selection = if self.selected_atom() == Some(atom) { None } else { Some(SketchSelection::Atom(atom)) };

            self.select(selection);
        }
    }

    pub(crate) fn pick_bond(&mut self, from: usize, to: usize) {
        self.stop_connecting();
        self.select(Some(SketchSelection::Bond(from, to)));
    }

    pub(crate) fn clear_selection(&mut self) {
        self.stop_connecting();
        self.select(None);
    }

    pub(crate) fn step_selection(&mut self, step: isize) {
        let count = self.sketch().atoms.len();

        if count == 0 {
            return;
        }

        let atom = match self.selected_atom() {
            None if step > 0 => 0,
            None => count - 1,
            Some(current) => (current as isize + step).rem_euclid(count as isize) as usize,
        };

        self.select(Some(SketchSelection::Atom(atom)));
    }

    pub(crate) fn start_connecting(&mut self) {
        self.anchor_key = self.selected_atom().and_then(|atom| self.sketch().key_at(atom));
    }

    pub(crate) fn stop_connecting(&mut self) {
        self.anchor_key = None;
    }

    pub(crate) fn link(&mut self) {
        let anchor = self.connecting_from();
        let selected = self.selected_atom();

        match (anchor, selected) {
            (None, _) => self.start_connecting(),
            (Some(anchor), Some(selected)) if selected != anchor => self.bond(anchor, selected),
            _ => self.stop_connecting(),
        }
    }

    pub(crate) fn set_bond_order(&mut self, order: u8) {
        let selection = self.selection();

        self.bond_order = order;

        if let Some(SketchSelection::Bond(from, to)) = selection {
            let next = self.sketch().with_bond(from, to, order);

            self.apply(next, selection);
        }
    }

    pub(crate) fn set_formal_charge(&mut self, formal_charge: Option<i32>) {
        if let Some(atom) = self.selected_atom() {
            let next = self.sketch().with_formal_charge(atom, formal_charge);

            self.apply(next, self.selection());
        }
    }

    pub(crate) fn remove_selected(&mut self) {
        match self.selection() {
            Some(SketchSelection::Atom(atom)) => {
                let next = self.sketch().without_atom(atom);

                self.apply(next, None);
            }
            Some(SketchSelection::Bond(from, to)) => {
                let next = self.sketch().without_bond(from, to);

                self.apply(next, None);
            }
            None => {}
        }
    }

    pub(crate) fn fill_hydrogens(&mut self, open_valences: &[u32]) {
        let next = self.sketch().with_hydrogens(open_valences, self.next_key);

        self.apply(next, self.selection());
    }

    pub(crate) fn load(&mut self, sketch: MoleculeSketch) {
        self.lineages += 1;
        self.next_key = self.next_key.max(sketch.highest_key().map_or(0, |key| key + 1));
        self.history.commit(SketchRevision { sketch, lineage: self.lineages });
        self.requested_selection = None;
        self.stop_connecting();
    }

    pub(crate) fn undo(&mut self) {
        self.history.undo();
    }

    pub(crate) fn redo(&mut self) {
        self.history.redo();
    }

    fn bond(&mut self, from: usize, to: usize) {
        self.stop_connecting();

        let next = self.sketch().with_bond(from, to, self.bond_order);

        self.apply(next, Some(SketchSelection::Bond(from, to)));
    }

    fn select(&mut self, selection: Option<SketchSelection>) {
        self.requested_selection = KeyedSelection::of(selection, self.sketch());
    }

    fn apply(&mut self, next: MoleculeSketch, selection: Option<SketchSelection>) {
        if next != *self.sketch() {
            self.next_key = self.next_key.max(next.highest_key().map_or(0, |key| key + 1));

            let lineage = self.lineage();

            self.history.commit(SketchRevision { sketch: next.clone(), lineage });
        }

        self.requested_selection = KeyedSelection::of(selection, &next);
    }
}
