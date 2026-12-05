use reaction_lab_render::Phase;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
pub(crate) enum MatterState {
    Solid,
    Liquid,
    Gas,
    Aqueous,
    Plasma,
}

impl MatterState {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Solid => "Solid",
            Self::Liquid => "Liquid",
            Self::Gas => "Gas",
            Self::Aqueous => "Aqueous",
            Self::Plasma => "Plasma",
        }
    }

    pub(crate) fn symbol(self) -> Option<&'static str> {
        match self {
            Self::Solid => Some("s"),
            Self::Liquid => Some("l"),
            Self::Gas => Some("g"),
            Self::Aqueous => Some("aq"),
            Self::Plasma => None,
        }
    }

    pub(crate) fn phase(self) -> Phase {
        match self {
            Self::Solid => Phase::Solid,
            Self::Liquid => Phase::Liquid,
            Self::Gas => Phase::Gas,
            Self::Aqueous => Phase::Aqueous,
            Self::Plasma => Phase::Plasma,
        }
    }
}
