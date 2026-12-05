use std::collections::HashMap;

use reaction_lab_render::ReactionScript;

use crate::bench_units::BenchUnits;
use crate::element_summary::ElementSummary;
use crate::gas_plans::GasPlans;
use crate::matter_state::MatterState;
use crate::precipitates::Precipitates;
use crate::reaction_energetics_of::ReactionEnergeticsOf;
use crate::reaction_summary::ReactionSummary;
use crate::reaction_timeline::ReactionTimeline;
use crate::substance_detail::SubstanceDetail;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct ReactionScriptBuilder<'a> {
    pub(crate) entries_before: &'a [WorkspaceItem],
    pub(crate) entries_after: &'a [WorkspaceItem],
    pub(crate) details: &'a HashMap<String, SubstanceDetail>,
    pub(crate) elements: &'a [ElementSummary],
    pub(crate) ambient_kelvin: f64,
    pub(crate) states_by_substance_id: &'a HashMap<String, MatterState>,
}

impl ReactionScriptBuilder<'_> {
    pub(crate) fn build(&self, reaction: &ReactionSummary, timeline: &ReactionTimeline) -> ReactionScript {
        let precipitate = Precipitates::plan_of(reaction, self.entries_after, self.details, self.elements);
        let mut units = BenchUnits::new();

        ReactionScript {
            duration_seconds: timeline.duration_seconds,
            phases: timeline.spans(),
            energetics: ReactionEnergeticsOf::reaction(reaction),
            ambient_kelvin: self.ambient_kelvin,
            mass_by_symbol: self.elements.iter().map(|element| (element.symbol.clone(), element.mass)).collect(),
            random_seed: reaction.id.clone(),
            gas: GasPlans::of(reaction, self.details, precipitate.as_ref(), self.ambient_kelvin),
            units_before: units.build(self.entries_before, self.details, self.elements, self.states_by_substance_id),
            units_after: units.build(self.entries_after, self.details, self.elements, self.states_by_substance_id),
            precipitate,
        }
    }
}
