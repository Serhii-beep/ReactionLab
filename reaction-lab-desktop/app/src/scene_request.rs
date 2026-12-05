#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SceneRequest {
    Fit,
    FocusUnit(String),
}
