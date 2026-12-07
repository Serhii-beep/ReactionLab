use reaction_lab_render::GasLook;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum GasLookName {
    CleanFlame,
    Steam,
    Precipitate,
    SootyFlame,
    IonicSmoke,
}

impl From<GasLookName> for GasLook {
    fn from(name: GasLookName) -> Self {
        match name {
            GasLookName::CleanFlame => Self::CleanFlame,
            GasLookName::Steam => Self::Steam,
            GasLookName::Precipitate => Self::Precipitate,
            GasLookName::SootyFlame => Self::SootyFlame,
            GasLookName::IonicSmoke => Self::IonicSmoke,
        }
    }
}
