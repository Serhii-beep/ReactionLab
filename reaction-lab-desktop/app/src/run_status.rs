#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunStatus {
    Idle,
    Preparing,
    Playing,
    Paused,
    Finished,
}
