use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
pub(crate) enum SubstanceKind {
    Molecular,
    Ionic,
    Metallic,
    Monatomic,
    NetworkCovalent,
}

impl SubstanceKind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Molecular => "Molecular",
            Self::Ionic => "Ionic",
            Self::Metallic => "Metallic",
            Self::Monatomic => "Monatomic",
            Self::NetworkCovalent => "NetworkCovalent",
        }
    }
}
