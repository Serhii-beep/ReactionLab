use reaction_lab_render::BondKind;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum BondKindName {
    Single,
    Double,
    Triple,
    Aromatic,
    Ionic,
    Hydrogen,
    Metallic,
}

impl From<BondKindName> for BondKind {
    fn from(name: BondKindName) -> Self {
        match name {
            BondKindName::Single => Self::Single,
            BondKindName::Double => Self::Double,
            BondKindName::Triple => Self::Triple,
            BondKindName::Aromatic => Self::Aromatic,
            BondKindName::Ionic => Self::Ionic,
            BondKindName::Hydrogen => Self::Hydrogen,
            BondKindName::Metallic => Self::Metallic,
        }
    }
}
