use crate::molecule_sketch::MoleculeSketch;
use crate::sketch_selection::SketchSelection;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyedSelection {
    Atom(u64),
    Bond(u64, u64),
}

impl KeyedSelection {
    pub(crate) fn of(selection: Option<SketchSelection>, sketch: &MoleculeSketch) -> Option<Self> {
        match selection? {
            SketchSelection::Atom(atom) => sketch.key_at(atom).map(Self::Atom),
            SketchSelection::Bond(from, to) => Some(Self::Bond(sketch.key_at(from)?, sketch.key_at(to)?)),
        }
    }

    pub(crate) fn resolved(self, sketch: &MoleculeSketch) -> Option<SketchSelection> {
        match self {
            Self::Atom(key) => sketch.index_of_key(key).map(SketchSelection::Atom),
            Self::Bond(from_key, to_key) => {
                let from = sketch.index_of_key(from_key)?;
                let to = sketch.index_of_key(to_key)?;

                sketch.bond_between(from, to).map(|_| SketchSelection::Bond(from, to))
            }
        }
    }
}
