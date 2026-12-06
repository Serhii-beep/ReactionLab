use crate::element_summary::ElementSummary;
use crate::reaction_summary::ReactionSummary;
use crate::saved_molecule::SavedMolecule;
use crate::substance_summary::SubstanceSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PaletteChoice {
    Substance(SubstanceSummary),
    Element(ElementSummary),
    Reaction(ReactionSummary),
    Molecule(SavedMolecule),
    Build,
    Conditions,
    AppAbout,
    CheckForUpdates,
}

impl PaletteChoice {
    pub(crate) fn identity(&self) -> String {
        match self {
            Self::Substance(substance) => format!("substance:{}", substance.id),
            Self::Element(element) => format!("element:{}", element.symbol),
            Self::Reaction(reaction) => format!("reaction:{}", reaction.id),
            Self::Molecule(molecule) => format!("molecule:{}", molecule.id),
            Self::Build => "action:build".to_string(),
            Self::Conditions => "action:conditions".to_string(),
            Self::AppAbout => "action:about".to_string(),
            Self::CheckForUpdates => "action:updates".to_string(),
        }
    }
}
