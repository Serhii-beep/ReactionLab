use std::collections::HashMap;

use crate::{GasPlan, LayoutUnit, PhaseSpans, PrecipitatePlan, ReactionEnergetics};

#[derive(Clone, Debug)]
pub struct ReactionScript {
    pub duration_seconds: f64,
    pub phases: PhaseSpans,
    pub energetics: ReactionEnergetics,
    pub ambient_kelvin: f64,
    pub mass_by_symbol: HashMap<String, f64>,
    pub random_seed: String,
    pub gas: Option<GasPlan>,
    pub precipitate: Option<PrecipitatePlan>,
    pub units_before: Vec<LayoutUnit>,
    pub units_after: Vec<LayoutUnit>,
}
