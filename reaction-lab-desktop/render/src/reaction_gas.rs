use glam::DVec3;

use crate::QualityTier;
use crate::easing::smooth_progress_between;
use crate::effect_work::EffectWork;
use crate::gas_feed::GasFeed;
use crate::gas_run::GasRun;
use crate::gas_snapshot_times::GasSnapshotTimes;
use crate::gas_tier::GasTier;
use crate::reaction_sparks::ReactionSparks;

pub(crate) struct ReactionGas {
    feed: Option<GasFeed>,
    snapshot_times: GasSnapshotTimes,
    requested_tier: GasTier,
    running_tier: GasTier,
    simulated_seconds: f64,
    shown: bool,
}

impl Default for ReactionGas {
    fn default() -> Self {
        Self {
            feed: None,
            snapshot_times: GasSnapshotTimes::default(),
            requested_tier: GasTier::of(QualityTier::High),
            running_tier: GasTier::of(QualityTier::High),
            simulated_seconds: 0.0,
            shown: false,
        }
    }
}

impl ReactionGas {
    const STEP_TOLERANCE_SECONDS: f64 = 1e-6;
    const VOXEL_STEPS_PER_FRAME: u64 = 4 * 128 * 128 * 128;
    const TAIL_SECONDS: f64 = 4.0;
    const TAIL_FADE_SECONDS: f64 = 1.5;
    const SMALLEST_SIDE_ANGSTROM: f64 = 6.0;
    const SIDE_PER_REACH: f64 = 5.0;

    pub(crate) fn airflow_seconds(&self) -> Option<f64> {
        self.shown.then_some(self.simulated_seconds)
    }

    pub(crate) fn shown(&self) -> bool {
        self.shown
    }

    pub(crate) fn steps_due(&self, elapsed_seconds: f64) -> bool {
        self.tail_end_seconds().is_some_and(|tail_end_seconds| {
            self.shown
                && self.simulated_seconds + self.running_tier.step_seconds
                    <= elapsed_seconds.min(tail_end_seconds) + Self::STEP_TOLERANCE_SECONDS
        })
    }

    pub(crate) fn begin(&mut self, run: Option<GasRun>, sparks: &mut ReactionSparks, work: &mut Vec<EffectWork>) {
        self.feed = run.map(GasFeed::new);
        self.restart(sparks, work);
    }

    pub(crate) fn set_elapsed(
        &mut self,
        elapsed_seconds: f64,
        sparks: &mut ReactionSparks,
        work: &mut Vec<EffectWork>,
    ) -> bool {
        let Some(tail_end_seconds) = self.tail_end_seconds() else {
            return false;
        };
        let reset = self.catch_up_to(elapsed_seconds, tail_end_seconds, sparks, work);

        if !self.shown {
            return reset;
        }

        let steps = self.step_to(elapsed_seconds.min(tail_end_seconds), sparks, work);

        if self.simulated_seconds + self.running_tier.step_seconds > tail_end_seconds + Self::STEP_TOLERANCE_SECONDS {
            self.hide(work);
        } else if steps > 0 || reset {
            let visible_share = 1.0
                - smooth_progress_between(
                    tail_end_seconds - Self::TAIL_FADE_SECONDS,
                    tail_end_seconds,
                    self.simulated_seconds,
                );

            work.push(EffectWork::GasRefresh { visible_share });
        }

        steps > 0 || reset
    }

    pub(crate) fn set_quality(&mut self, tier: QualityTier, sparks: &mut ReactionSparks, work: &mut Vec<EffectWork>) {
        let requested_tier = GasTier::of(tier);
        let coarser = requested_tier.voxels_per_side < self.running_tier.voxels_per_side && self.shown;

        self.requested_tier = requested_tier;

        if coarser {
            self.restart(sparks, work);
        }
    }

    fn tail_end_seconds(&self) -> Option<f64> {
        self.feed.as_ref().map(|feed| feed.run().trace.schedule.duration_seconds + Self::TAIL_SECONDS)
    }

    fn catch_up_to(
        &mut self,
        elapsed_seconds: f64,
        tail_end_seconds: f64,
        sparks: &mut ReactionSparks,
        work: &mut Vec<EffectWork>,
    ) -> bool {
        let rewinding = elapsed_seconds < self.simulated_seconds - Self::STEP_TOLERANCE_SECONDS;
        let appearing = self.running_tier.voxels_per_side == 0
            && self.requested_tier.voxels_per_side > 0
            && elapsed_seconds < tail_end_seconds;

        if appearing || (rewinding && self.requested_tier != self.running_tier) {
            self.restart(sparks, work);

            return true;
        }

        if rewinding {
            self.rewind(elapsed_seconds, sparks, work);
        }

        rewinding
    }

    fn rewind(&mut self, elapsed_seconds: f64, sparks: &mut ReactionSparks, work: &mut Vec<EffectWork>) {
        let snapshot = self.snapshot_times.latest_by(elapsed_seconds);

        if !self.shown {
            self.reveal(work);
        } else if snapshot.is_none() {
            work.push(EffectWork::GasClear);
        }

        self.simulated_seconds = snapshot.map_or(0.0, |(_, seconds)| seconds);

        if let Some((index, seconds)) = snapshot {
            work.push(EffectWork::GasRestoreSnapshot(index));
            sparks.resume(seconds, work);
        }
    }

    fn step_to(&mut self, target_seconds: f64, sparks: &mut ReactionSparks, work: &mut Vec<EffectWork>) -> usize {
        let Some(feed) = &self.feed else {
            return 0;
        };
        let GasTier { step_seconds, voxels_per_side, .. } = self.running_tier;
        let max_steps =
            Self::VOXEL_STEPS_PER_FRAME.checked_div(u64::from(voxels_per_side).pow(3)).unwrap_or(u64::MAX).max(1);
        let mut steps = 0;

        while self.simulated_seconds + step_seconds <= target_seconds + Self::STEP_TOLERANCE_SECONDS
            && (steps as u64) < max_steps
        {
            let middle_seconds = self.simulated_seconds + step_seconds / 2.0;

            work.push(EffectWork::GasStep {
                step_seconds,
                sources: feed.sources_at(middle_seconds),
                obstacles: feed.obstacles_at(middle_seconds),
            });
            self.simulated_seconds += step_seconds;
            sparks.ride(self.simulated_seconds, work);

            if self.snapshot_times.due(self.simulated_seconds) {
                self.snapshot_times.take(self.simulated_seconds);
                work.push(EffectWork::GasTakeSnapshot);
                sparks.keep(self.simulated_seconds, work);
            }

            steps += 1;
        }

        steps
    }

    fn restart(&mut self, sparks: &mut ReactionSparks, work: &mut Vec<EffectWork>) {
        self.simulated_seconds = 0.0;
        self.running_tier = self.requested_tier;
        sparks.forget(work);
        self.snapshot_times.release();
        work.push(EffectWork::GasReleaseSnapshots);

        let Some(feed) = self.feed.as_ref().filter(|_| self.running_tier.voxels_per_side > 0) else {
            self.hide(work);

            return;
        };

        self.snapshot_times.plan(feed.run().trace.schedule.duration_seconds, self.running_tier.snapshot_count);
        self.reveal(work);
    }

    fn reveal(&mut self, work: &mut Vec<EffectWork>) {
        let Some(feed) = &self.feed else {
            return;
        };
        let run = feed.run();
        let trace = &run.trace;
        let side_angstrom =
            Self::SMALLEST_SIDE_ANGSTROM.max(Self::SIDE_PER_REACH * feed.reach_at(trace.schedule.release_seconds));

        work.push(EffectWork::GasReveal {
            voxels_per_side: self.running_tier.voxels_per_side,
            origin: DVec3::new(trace.meeting.x - side_angstrom / 2.0, 0.0, trace.meeting.z - side_angstrom / 2.0),
            side_angstrom,
            look: run.look,
            particle_albedo: run.particles.as_ref().map(|particles| particles.albedo),
            ambient_kelvin: trace.ambient_kelvin,
        });
        self.shown = true;
    }

    fn hide(&mut self, work: &mut Vec<EffectWork>) {
        self.shown = false;
        work.push(EffectWork::GasHide);
    }
}
