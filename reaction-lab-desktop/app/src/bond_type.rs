use reaction_lab_render::BondKind;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
pub(crate) enum BondType {
    Single,
    Double,
    Triple,
    Aromatic,
    Ionic,
    Hydrogen,
    Metallic,
}

impl BondType {
    pub(crate) fn kind(self) -> BondKind {
        match self {
            Self::Single => BondKind::Single,
            Self::Double => BondKind::Double,
            Self::Triple => BondKind::Triple,
            Self::Aromatic => BondKind::Aromatic,
            Self::Ionic => BondKind::Ionic,
            Self::Hydrogen => BondKind::Hydrogen,
            Self::Metallic => BondKind::Metallic,
        }
    }
}
