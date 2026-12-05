use std::sync::Arc;

use glam::DVec3;

use crate::PhaseSpan;
use crate::dynamics_recording::DynamicsRecording;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::easing::smooth_progress_between;
use crate::energy_ledger::EnergyLedger;
use crate::radius_blend::RadiusBlend;
use crate::recorded_bond::RecordedBond;
use crate::three_math::lerped;

#[derive(Clone)]
pub(crate) struct ReactionTrace {
    pub(crate) schedule: DynamicsSchedule,
    pub(crate) random_seed: String,
    pub(crate) atom_count: usize,
    pub(crate) reactant_unit_ids: Vec<String>,
    pub(crate) breaking_bonds: Vec<RecordedBond>,
    pub(crate) forming_bonds: Vec<RecordedBond>,
    pub(crate) meeting: DVec3,
    pub(crate) ambient_kelvin: f64,
    pub(crate) radius_blend: Arc<RadiusBlend>,
    pub(crate) ledger: Arc<EnergyLedger>,
    pub(crate) recording: Arc<DynamicsRecording>,
    pub(crate) rest_places: Arc<Vec<DVec3>>,
    pub(crate) landing: PhaseSpan,
}

impl ReactionTrace {
    pub(crate) fn radius_at(&self, atom_index: usize, seconds: f64) -> f64 {
        self.radius_blend.radius_at(atom_index, seconds)
    }

    pub(crate) fn temperature_kelvin_at(&self, atom_index: usize, seconds: f64) -> f64 {
        self.ledger.temperature_kelvin_at(atom_index, seconds)
    }

    pub(crate) fn place_at(&self, atom_index: usize, seconds: f64) -> DVec3 {
        lerped(
            self.recording.position_at(atom_index, seconds),
            self.rest_places[atom_index],
            smooth_progress_between(self.landing.start, self.landing.end, seconds),
        )
    }
}
