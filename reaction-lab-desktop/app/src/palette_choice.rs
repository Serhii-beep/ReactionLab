use crate::element_summary::ElementSummary;
use crate::reaction_summary::ReactionSummary;
use crate::substance_summary::SubstanceSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PaletteChoice {
    Substance(SubstanceSummary),
    Element(ElementSummary),
    Reaction(ReactionSummary),
}

impl PaletteChoice {
    pub(crate) fn identity(&self) -> String {
        match self {
            Self::Substance(substance) => format!("substance:{}", substance.id),
            Self::Element(element) => format!("element:{}", element.symbol),
            Self::Reaction(reaction) => format!("reaction:{}", reaction.id),
        }
    }
}
