#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FetchPolicy {
    Resilient,
    ReleaseAnswer,
}
