use crate::reaction_phase_name::ReactionPhaseName;
use crate::reaction_summary::ReactionSummary;
use crate::reaction_timeline::ReactionTimeline;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EnergyProfile {
    pub(crate) enthalpy_kilojoules_per_mole: f64,
    pub(crate) activation_kilojoules_per_mole: Option<f64>,
    pub(crate) rise_seconds: f64,
    pub(crate) peak_seconds: f64,
    pub(crate) settle_seconds: f64,
}

impl EnergyProfile {
    pub(crate) fn of(reaction: &ReactionSummary, timeline: &ReactionTimeline) -> Option<Self> {
        let enthalpy = reaction.enthalpy_kilojoules_per_mole?;

        Some(Self {
            enthalpy_kilojoules_per_mole: enthalpy,
            activation_kilojoules_per_mole: reaction.activation_energy_kilojoules_per_mole,
            rise_seconds: timeline.phase(ReactionPhaseName::Collision).start_seconds,
            peak_seconds: timeline.spans().swap_seconds(timeline.duration_seconds),
            settle_seconds: timeline.phase(ReactionPhaseName::Separation).start_seconds,
        })
    }

    pub(crate) fn energy_at(&self, seconds: f64) -> f64 {
        let enthalpy = self.enthalpy_kilojoules_per_mole;

        let Some(activation) = self.activation_kilojoules_per_mole else {
            return enthalpy * Self::progress_between(self.rise_seconds, self.settle_seconds, seconds);
        };

        if seconds <= self.peak_seconds {
            return activation * Self::smooth_progress_between(self.rise_seconds, self.peak_seconds, seconds);
        }

        activation
            + (enthalpy - activation) * Self::smooth_progress_between(self.peak_seconds, self.settle_seconds, seconds)
    }

    pub(crate) fn enthalpy_share_at(&self, seconds: f64) -> f64 {
        let enthalpy = self.enthalpy_kilojoules_per_mole;

        if enthalpy == 0.0 { 0.0 } else { (self.energy_at(seconds) / enthalpy).clamp(0.0, 1.0) }
    }

    fn progress_between(start_seconds: f64, end_seconds: f64, seconds: f64) -> f64 {
        if end_seconds <= start_seconds {
            return if seconds >= end_seconds { 1.0 } else { 0.0 };
        }

        ((seconds - start_seconds) / (end_seconds - start_seconds)).clamp(0.0, 1.0)
    }

    fn smooth_progress_between(start_seconds: f64, end_seconds: f64, seconds: f64) -> f64 {
        let progress = Self::progress_between(start_seconds, end_seconds, seconds);

        progress * progress * (3.0 - 2.0 * progress)
    }
}
