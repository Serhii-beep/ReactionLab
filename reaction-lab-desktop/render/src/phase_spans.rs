use crate::PhaseSpan;
use crate::dynamics_schedule::DynamicsSchedule;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseSpans {
    pub approach: PhaseSpan,
    pub collision: PhaseSpan,
    pub bonds_break: PhaseSpan,
    pub transition_state: PhaseSpan,
    pub bonds_form: PhaseSpan,
    pub separation: PhaseSpan,
}

impl PhaseSpans {
    pub fn release_seconds(&self, duration_seconds: f64) -> f64 {
        DynamicsSchedule::of(self, duration_seconds).release_seconds
    }

    pub fn swap_seconds(&self, duration_seconds: f64) -> f64 {
        DynamicsSchedule::of(self, duration_seconds).swap_seconds()
    }
}
