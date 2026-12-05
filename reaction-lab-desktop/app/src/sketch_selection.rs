#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SketchSelection {
    Atom(usize),
    Bond(usize, usize),
}
