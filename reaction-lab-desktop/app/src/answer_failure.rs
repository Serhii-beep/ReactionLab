#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnswerFailure {
    NotFound,
    Rejected,
    Unavailable,
    Failed,
}
