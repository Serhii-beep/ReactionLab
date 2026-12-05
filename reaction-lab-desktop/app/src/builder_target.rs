#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuilderTarget {
    Atom(u64),
    OpenValence { owner_key: u64, stub: usize },
    Bond(u64, u64),
}
