#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConditionsFixKind {
    Heat,
    Cool,
    Standard,
}

impl ConditionsFixKind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Heat => "heat",
            Self::Cool => "cool",
            Self::Standard => "standard",
        }
    }
}
