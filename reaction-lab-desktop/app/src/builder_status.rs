use crate::builder_status_tone::BuilderStatusTone;
use crate::chem_formula_view::ChemFormulaView;
use crate::sketch_description::SketchDescription;
use crate::valence_status::ValenceStatus;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BuilderStatus {
    pub(crate) key: &'static str,
    pub(crate) count: Option<usize>,
    pub(crate) charge: Option<String>,
    pub(crate) tone: BuilderStatusTone,
}

impl BuilderStatus {
    pub(crate) fn of(
        empty: bool,
        description: Option<&SketchDescription>,
        failed: bool,
        connected: bool,
    ) -> Option<Self> {
        let plain = |key, tone| Self { key, count: None, charge: None, tone };

        if failed {
            return Some(plain("failed", BuilderStatusTone::Danger));
        }

        if empty {
            return Some(plain("empty", BuilderStatusTone::Neutral));
        }

        let description = description?;
        let incomplete = description.atoms.iter().filter(|atom| atom.status == ValenceStatus::NeedsBonds).count();

        Some(if description.atoms.iter().any(|atom| atom.status == ValenceStatus::Unchecked) {
            plain("unknownElement", BuilderStatusTone::Danger)
        } else if description.atoms.iter().any(|atom| atom.status == ValenceStatus::TooManyBonds) {
            plain("tooManyBonds", BuilderStatusTone::Danger)
        } else if incomplete > 0 {
            Self { key: "incomplete", count: Some(incomplete), charge: None, tone: BuilderStatusTone::Warning }
        } else if description.geometry_error.is_some() {
            plain("noGeometry", BuilderStatusTone::Warning)
        } else if !connected {
            plain("fragments", BuilderStatusTone::Warning)
        } else if description.charge == 0 {
            plain("complete", BuilderStatusTone::Success)
        } else {
            Self {
                key: "ion",
                count: None,
                charge: Some(ChemFormulaView::charge_text(description.charge).unwrap_or_default()),
                tone: BuilderStatusTone::Neutral,
            }
        })
    }
}
