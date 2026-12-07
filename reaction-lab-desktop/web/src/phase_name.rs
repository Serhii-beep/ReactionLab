use reaction_lab_render::Phase;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PhaseName {
    Solid,
    Liquid,
    Gas,
    Aqueous,
    Plasma,
}

impl From<PhaseName> for Phase {
    fn from(name: PhaseName) -> Self {
        match name {
            PhaseName::Solid => Self::Solid,
            PhaseName::Liquid => Self::Liquid,
            PhaseName::Gas => Self::Gas,
            PhaseName::Aqueous => Self::Aqueous,
            PhaseName::Plasma => Self::Plasma,
        }
    }
}
