use std::collections::HashMap;

use reaction_lab_render::{LayoutUnit, Phase, PrecipitatePlan};

use crate::bench_units::BenchUnits;
use crate::crystal_lattice::CrystalLattice;
use crate::crystal_structure::CrystalStructure;
use crate::element_summary::ElementSummary;
use crate::ionic_formula::IonicFormula;
use crate::matter_state::MatterState;
use crate::participant_role::ParticipantRole;
use crate::reaction_summary::ReactionSummary;
use crate::substance_detail::SubstanceDetail;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct Precipitates;

impl Precipitates {
    const CRYSTALLITE_IONS: u32 = 16;

    pub(crate) fn plan_of(
        reaction: &ReactionSummary,
        entries_after: &[WorkspaceItem],
        details: &HashMap<String, SubstanceDetail>,
        elements: &[ElementSummary],
    ) -> Option<PrecipitatePlan> {
        if !reaction
            .participants_in(ParticipantRole::Reactant)
            .any(|participant| participant.state == Some(MatterState::Aqueous))
        {
            return None;
        }

        reaction
            .participants_in(ParticipantRole::Product)
            .filter(|participant| participant.state == Some(MatterState::Solid))
            .find_map(|product| {
                let detail = details.get(&product.substance_id)?;
                let formula = IonicFormula::parse(&detail.formula)?;

                Some(Self::plan(detail, &formula, entries_after, elements))
            })
    }

    fn plan(
        detail: &SubstanceDetail,
        formula: &IonicFormula,
        entries_after: &[WorkspaceItem],
        elements: &[ElementSummary],
    ) -> PrecipitatePlan {
        let bench_count = entries_after
            .iter()
            .find(|entry| entry.substance.id == detail.id)
            .map_or(0, |entry| entry.count)
            .min(BenchUnits::MAX_COPIES);
        let ions_per_unit: u32 =
            formula.cations.iter().chain(formula.anions.iter()).map(|ion| ion.count).sum::<u32>().max(1);
        let unit_count = bench_count.max(Self::CRYSTALLITE_IONS.div_ceil(ions_per_unit));
        let elements_by_symbol: HashMap<&str, &ElementSummary> =
            elements.iter().map(|element| (element.symbol.as_str(), element)).collect();
        let lattice = CrystalLattice::crystallite_of(
            formula,
            CrystalStructure::of(&detail.formula, formula),
            unit_count as usize,
        )
        .unwrap_or_default();
        let stand_ins = lattice
            .iter()
            .skip(bench_count as usize)
            .enumerate()
            .map(|(index, ions)| {
                let (atoms, bonds) = BenchUnits::unit_of_ions(ions, Phase::Solid, &elements_by_symbol);

                LayoutUnit {
                    id: format!("{}#solution{index}", detail.id),
                    substance_id: detail.id.clone(),
                    atoms,
                    bonds,
                    crystallite: true,
                }
            })
            .collect();

        PrecipitatePlan { substance_id: detail.id.clone(), stand_ins }
    }
}
