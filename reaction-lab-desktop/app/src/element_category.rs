use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
pub(crate) enum ElementCategory {
    AlkaliMetal,
    AlkalineEarthMetal,
    TransitionMetal,
    PostTransitionMetal,
    Metalloid,
    NonMetal,
    Halogen,
    NobleGas,
    Lanthanide,
    Actinide,
    #[serde(other)]
    Unknown,
}

impl ElementCategory {
    pub(crate) const LEGEND: [Self; 10] = [
        Self::AlkaliMetal,
        Self::AlkalineEarthMetal,
        Self::TransitionMetal,
        Self::PostTransitionMetal,
        Self::Metalloid,
        Self::NonMetal,
        Self::Halogen,
        Self::NobleGas,
        Self::Lanthanide,
        Self::Actinide,
    ];

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::AlkaliMetal => "AlkaliMetal",
            Self::AlkalineEarthMetal => "AlkalineEarthMetal",
            Self::TransitionMetal => "TransitionMetal",
            Self::PostTransitionMetal => "PostTransitionMetal",
            Self::Metalloid => "Metalloid",
            Self::NonMetal => "NonMetal",
            Self::Halogen => "Halogen",
            Self::NobleGas => "NobleGas",
            Self::Lanthanide => "Lanthanide",
            Self::Actinide => "Actinide",
            Self::Unknown => "Unknown",
        }
    }
}
