#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RunEvent {
    Started(String),
    Finished(String),
    Failed,
}
