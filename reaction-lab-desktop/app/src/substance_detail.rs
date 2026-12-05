use serde::Deserialize;

use crate::matter_state::MatterState;
use crate::molecular_structure::MolecularStructure;
use crate::substance_kind::SubstanceKind;
use crate::substance_summary::SubstanceSummary;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubstanceDetail {
    pub(crate) id: String,
    pub(crate) formula: String,
    pub(crate) hill_formula: String,
    pub(crate) name: String,
    pub(crate) iupac_name: Option<String>,
    pub(crate) description: Option<String>,
    pub(crate) safety_information: Option<String>,
    #[serde(default)]
    pub(crate) common_names: Vec<String>,
    #[serde(default)]
    pub(crate) uses: Vec<String>,
    #[serde(default)]
    pub(crate) interesting_facts: Vec<String>,
    pub(crate) kind: SubstanceKind,
    pub(crate) is_organic: bool,
    pub(crate) state_at_room_temperature: Option<MatterState>,
    pub(crate) weight_grams_per_mole: Option<f64>,
    pub(crate) category: Option<String>,
    pub(crate) structure: Option<MolecularStructure>,
}

impl SubstanceDetail {
    pub(crate) fn summary(&self) -> SubstanceSummary {
        SubstanceSummary {
            id: self.id.clone(),
            formula: self.formula.clone(),
            name: self.name.clone(),
            kind: self.kind,
            is_organic: self.is_organic,
            state_at_room_temperature: self.state_at_room_temperature,
            weight_grams_per_mole: self.weight_grams_per_mole,
            category: self.category.clone(),
        }
    }

    pub(crate) fn has_curated_text(&self) -> bool {
        self.description.is_some()
            || self.safety_information.is_some()
            || !self.common_names.is_empty()
            || !self.uses.is_empty()
            || !self.interesting_facts.is_empty()
    }
}
