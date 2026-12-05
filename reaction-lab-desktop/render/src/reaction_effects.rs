use crate::effect_work::EffectWork;
use crate::gas_run::GasRun;
use crate::reaction_gas::ReactionGas;
use crate::reaction_sparks::ReactionSparks;
use crate::reaction_trace::ReactionTrace;
use crate::{QualityLevel, QualityTier};

#[derive(Default)]
pub(crate) struct ReactionEffects {
    gas: ReactionGas,
    sparks: ReactionSparks,
    work: Vec<EffectWork>,
}

impl ReactionEffects {
    pub(crate) fn begin(&mut self, trace: &ReactionTrace, gas_run: Option<GasRun>) {
        self.gas.begin(gas_run, &mut self.sparks, &mut self.work);
        self.sparks.begin(Some(trace), &mut self.work);
    }

    pub(crate) fn set_elapsed(&mut self, elapsed_seconds: f64) -> bool {
        self.sparks.rewind_to(elapsed_seconds, &mut self.work);

        let gas_stepped = self.gas.set_elapsed(elapsed_seconds, &mut self.sparks, &mut self.work);
        let sparks_stepped = self.sparks.set_elapsed(elapsed_seconds, self.gas.airflow_seconds(), &mut self.work);

        gas_stepped || sparks_stepped
    }

    pub(crate) fn set_quality(&mut self, level: &QualityLevel) {
        let spark_budget = match level.tier {
            QualityTier::High => 1.0,
            QualityTier::Medium => 0.6,
            QualityTier::Low => 0.35,
        };

        self.gas.set_quality(level.tier, &mut self.sparks, &mut self.work);
        self.sparks.set_budget(spark_budget * level.resolution_scale, &mut self.work);
    }

    pub(crate) fn end(&mut self) {
        self.gas.begin(None, &mut self.sparks, &mut self.work);
        self.sparks.begin(None, &mut self.work);
    }

    pub(crate) fn steps_due(&self, elapsed_seconds: f64) -> bool {
        let reachable_seconds =
            self.gas.airflow_seconds().map_or(elapsed_seconds, |airflow| elapsed_seconds.min(airflow));

        self.gas.steps_due(elapsed_seconds) || self.sparks.steps_due(reachable_seconds)
    }

    pub(crate) fn shown(&self) -> bool {
        self.gas.shown() || self.sparks.shown()
    }

    pub(crate) fn take_work(&mut self) -> Vec<EffectWork> {
        std::mem::take(&mut self.work)
    }
}
