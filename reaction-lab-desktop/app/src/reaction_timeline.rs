use reaction_lab_render::{PhaseSpan, PhaseSpans};

use crate::reaction_phase::ReactionPhase;
use crate::reaction_phase_name::ReactionPhaseName;
use crate::reaction_summary::ReactionSummary;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ReactionTimeline {
    pub(crate) duration_seconds: f64,
    pub(crate) phases: [ReactionPhase; 6],
}

impl ReactionTimeline {
    pub(crate) const DEFAULT_RUN_SECONDS: f64 = 5.0;
    const CATALOG_PACE_FACTOR: f64 = 5.0 / 3.0;
    const INNER_SHARE_WITHOUT_BARRIER: f64 = 0.35;
    const INNER_SHARE_PER_BARRIER: f64 = 0.15;
    const COLLISION_WEIGHT: f64 = 8.0 / 39.0;
    const BONDS_BREAK_WEIGHT: f64 = 10.0 / 39.0;
    const TRANSITION_STATE_WEIGHT: f64 = 9.0 / 39.0;
    const BONDS_FORM_WEIGHT: f64 = 12.0 / 39.0;
    const APPROACH_SHARE_OF_OUTER: f64 = 28.0 / 61.0;
    const BARRIER_REFERENCE_KILOJOULES_PER_MOLE: f64 = 250.0;

    pub(crate) fn of(duration_seconds: f64, activation_barrier: f64) -> Self {
        let inner_seconds =
            (Self::INNER_SHARE_WITHOUT_BARRIER + Self::INNER_SHARE_PER_BARRIER * activation_barrier) * duration_seconds;
        let phase = |name, start_seconds: f64, length_seconds: f64| ReactionPhase {
            name,
            start_seconds,
            end_seconds: start_seconds + length_seconds,
        };
        let approach =
            phase(ReactionPhaseName::Approach, 0.0, (duration_seconds - inner_seconds) * Self::APPROACH_SHARE_OF_OUTER);
        let collision =
            phase(ReactionPhaseName::Collision, approach.end_seconds, inner_seconds * Self::COLLISION_WEIGHT);
        let bonds_break =
            phase(ReactionPhaseName::BondsBreak, collision.end_seconds, inner_seconds * Self::BONDS_BREAK_WEIGHT);
        let transition_state = phase(
            ReactionPhaseName::TransitionState,
            bonds_break.end_seconds,
            inner_seconds * Self::TRANSITION_STATE_WEIGHT,
        );
        let bonds_form =
            phase(ReactionPhaseName::BondsForm, transition_state.end_seconds, inner_seconds * Self::BONDS_FORM_WEIGHT);
        let separation =
            phase(ReactionPhaseName::Separation, bonds_form.end_seconds, duration_seconds - bonds_form.end_seconds);

        Self { duration_seconds, phases: [approach, collision, bonds_break, transition_state, bonds_form, separation] }
    }

    pub(crate) fn of_reaction(reaction: &ReactionSummary) -> Self {
        let seconds = reaction
            .animation_duration_milliseconds
            .map_or(Self::DEFAULT_RUN_SECONDS, |milliseconds| (milliseconds / 1000.0) * Self::CATALOG_PACE_FACTOR);
        let barrier = (reaction.activation_energy_kilojoules_per_mole.unwrap_or(0.0)
            / Self::BARRIER_REFERENCE_KILOJOULES_PER_MOLE)
            .clamp(0.0, 1.0);

        Self::of(seconds, barrier)
    }

    pub(crate) fn phase(&self, name: ReactionPhaseName) -> ReactionPhase {
        self.phases.iter().copied().find(|phase| phase.name == name).unwrap_or(self.phases[5])
    }

    pub(crate) fn phase_at(&self, seconds: f64) -> ReactionPhase {
        self.phases.iter().copied().find(|phase| seconds < phase.end_seconds).unwrap_or(self.phases[5])
    }

    pub(crate) fn spans(&self) -> PhaseSpans {
        let span = |name| {
            let phase = self.phase(name);

            PhaseSpan { start: phase.start_seconds, end: phase.end_seconds }
        };

        PhaseSpans {
            approach: span(ReactionPhaseName::Approach),
            collision: span(ReactionPhaseName::Collision),
            bonds_break: span(ReactionPhaseName::BondsBreak),
            transition_state: span(ReactionPhaseName::TransitionState),
            bonds_form: span(ReactionPhaseName::BondsForm),
            separation: span(ReactionPhaseName::Separation),
        }
    }
}
