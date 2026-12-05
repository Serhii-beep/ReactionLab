#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CacheEntry {
    Manifest,
    Document { name: String },
    Answer { release: String, path: String },
}

impl CacheEntry {
    pub(crate) fn is_immutable(&self) -> bool {
        !matches!(self, Self::Manifest)
    }
}
