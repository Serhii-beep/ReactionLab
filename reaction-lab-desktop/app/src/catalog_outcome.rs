#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CatalogOutcome {
    Answered { body: String, release: Option<String> },
    NotFound,
    Rejected,
    Unreachable,
    Unavailable,
    Failed,
}
