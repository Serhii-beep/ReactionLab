use std::collections::HashMap;

use reaction_lab_render::ReactionScript;
use serde::Deserialize;

use crate::energetics_description::EnergeticsDescription;
use crate::gas_plan_description::GasPlanDescription;
use crate::phase_spans_description::PhaseSpansDescription;
use crate::precipitate_plan_description::PrecipitatePlanDescription;
use crate::unit_description::UnitDescription;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReactionScriptDescription {
    duration_seconds: f64,
    phases: PhaseSpansDescription,
    energetics: EnergeticsDescription,
    ambient_kelvin: f64,
    mass_by_symbol: HashMap<String, f64>,
    random_seed: String,
    gas: Option<GasPlanDescription>,
    precipitate: Option<PrecipitatePlanDescription>,
    units_before: Vec<UnitDescription>,
    units_after: Vec<UnitDescription>,
}

impl From<ReactionScriptDescription> for ReactionScript {
    fn from(script: ReactionScriptDescription) -> Self {
        Self {
            duration_seconds: script.duration_seconds,
            phases: script.phases.into(),
            energetics: script.energetics.into(),
            ambient_kelvin: script.ambient_kelvin,
            mass_by_symbol: script.mass_by_symbol,
            random_seed: script.random_seed,
            gas: script.gas.map(Into::into),
            precipitate: script.precipitate.map(Into::into),
            units_before: script.units_before.into_iter().map(Into::into).collect(),
            units_after: script.units_after.into_iter().map(Into::into).collect(),
        }
    }
}
