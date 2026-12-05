#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum IonRole {
    Cation,
    Anion,
}

impl IonRole {
    pub(crate) fn partner(self) -> Self {
        match self {
            Self::Cation => Self::Anion,
            Self::Anion => Self::Cation,
        }
    }
}
