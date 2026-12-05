#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EngineState {
    Waiting,
    Loading,
    Ready,
    Unavailable(String),
}
