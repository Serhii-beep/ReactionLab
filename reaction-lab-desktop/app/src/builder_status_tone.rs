#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuilderStatusTone {
    Neutral,
    Warning,
    Danger,
    Success,
}
