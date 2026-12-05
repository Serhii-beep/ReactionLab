#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChargeBadge {
    pub(crate) text: String,
    pub(crate) inferred: bool,
    pub(crate) left: f32,
    pub(crate) top: f32,
}
