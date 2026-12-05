use crate::PhaseSpans;
use crate::anti_bonding_weights::AntiBondingWeights;
use crate::contact_rigidity::ContactRigidity;
use crate::easing::smooth_progress_between;
use crate::molecule_side::MoleculeSide;

#[derive(Clone, Copy, Debug)]
pub(crate) struct DynamicsSchedule {
    pub(crate) duration_seconds: f64,
    pub(crate) approach_end_seconds: f64,
    pub(crate) collision_start_seconds: f64,
    pub(crate) collision_end_seconds: f64,
    pub(crate) bonds_break_start_seconds: f64,
    pub(crate) switch_start_seconds: f64,
    pub(crate) switch_end_seconds: f64,
    pub(crate) release_seconds: f64,
}

impl DynamicsSchedule {
    const SWITCH_OPENING_SHARE: f64 = 0.2;
    const SWITCH_CLOSING_SHARE: f64 = 0.1;
    const RELEASE_SHARE_OF_SWITCH: f64 = 0.65;
    const LET_GO_LEAD_SECONDS: f64 = 0.05;
    const LET_GO_SHARE_OF_COLLISION: f64 = 0.3;
    const RELEASE_HANDOFF_SECONDS: f64 = 0.15;

    pub(crate) fn of(phases: &PhaseSpans, duration_seconds: f64) -> Self {
        let (transition_state, bonds_form) = (phases.transition_state, phases.bonds_form);
        let switch_start_seconds =
            transition_state.start + Self::SWITCH_OPENING_SHARE * (transition_state.end - transition_state.start);
        let switch_end_seconds =
            transition_state.end + Self::SWITCH_CLOSING_SHARE * (bonds_form.end - bonds_form.start);

        Self {
            duration_seconds,
            approach_end_seconds: phases.approach.end,
            collision_start_seconds: phases.collision.start,
            collision_end_seconds: phases.collision.end,
            bonds_break_start_seconds: phases.bonds_break.start,
            switch_start_seconds,
            switch_end_seconds,
            release_seconds: switch_start_seconds
                + Self::RELEASE_SHARE_OF_SWITCH * (switch_end_seconds - switch_start_seconds),
        }
    }

    pub(crate) fn product_weight_at(&self, seconds: f64) -> f64 {
        smooth_progress_between(self.switch_start_seconds, self.switch_end_seconds, seconds)
    }

    pub(crate) fn swap_seconds(&self) -> f64 {
        (self.switch_start_seconds + self.switch_end_seconds) / 2.0
    }

    pub(crate) fn approach_weight_at(&self, seconds: f64) -> f64 {
        let let_go_end_seconds = self.collision_start_seconds
            + Self::LET_GO_SHARE_OF_COLLISION * (self.collision_end_seconds - self.collision_start_seconds);

        1.0 - smooth_progress_between(
            self.collision_start_seconds - Self::LET_GO_LEAD_SECONDS,
            let_go_end_seconds,
            seconds,
        )
    }

    pub(crate) fn contact_rigidity_at(&self, seconds: f64) -> ContactRigidity {
        if seconds < self.switch_start_seconds {
            return ContactRigidity {
                grouping: MoleculeSide::Reactants,
                whole_molecule_share: self.approach_weight_at(seconds),
            };
        }

        let handoff_start_seconds =
            (self.release_seconds - Self::RELEASE_HANDOFF_SECONDS).max(self.switch_start_seconds);

        ContactRigidity {
            grouping: MoleculeSide::Products,
            whole_molecule_share: smooth_progress_between(handoff_start_seconds, self.release_seconds, seconds),
        }
    }

    pub(crate) fn anti_bonding_weights_at(&self, seconds: f64) -> AntiBondingWeights {
        AntiBondingWeights {
            reactant: 1.0 - self.approach_weight_at(seconds),
            product: 1.0
                - smooth_progress_between(
                    self.release_seconds,
                    self.release_seconds + Self::RELEASE_HANDOFF_SECONDS,
                    seconds,
                ),
        }
    }
}
