use crate::effect_work::EffectWork;
use crate::js_round::js_round;
use crate::reaction_trace::ReactionTrace;
use crate::spark_launch::SparkLaunch;
use crate::spark_planner::SparkPlanner;

pub(crate) struct ReactionSparks {
    launch_count: usize,
    last_spark_seconds: f64,
    simulated_seconds: f64,
    budget_scale: f64,
    rode_since_shown: bool,
    kept_seconds: Vec<f64>,
}

impl Default for ReactionSparks {
    fn default() -> Self {
        Self {
            launch_count: 0,
            last_spark_seconds: 0.0,
            simulated_seconds: 0.0,
            budget_scale: 1.0,
            rode_since_shown: false,
            kept_seconds: Vec::new(),
        }
    }
}

impl ReactionSparks {
    const STEP_SECONDS: f64 = 1.0 / 60.0;
    const STEP_TOLERANCE_SECONDS: f64 = 1e-6;
    const MAX_STEPS_PER_FRAME: usize = 240;

    pub(crate) fn shown(&self) -> bool {
        self.launch_count > 0 && self.simulated_seconds <= self.last_spark_seconds
    }

    pub(crate) fn steps_due(&self, reachable_seconds: f64) -> bool {
        self.launch_count > 0
            && self.simulated_seconds + Self::STEP_SECONDS
                <= reachable_seconds.min(self.last_spark_seconds + Self::STEP_SECONDS) + Self::STEP_TOLERANCE_SECONDS
    }

    pub(crate) fn begin(&mut self, trace: Option<&ReactionTrace>, work: &mut Vec<EffectWork>) {
        let launches = trace.map_or_else(Vec::new, SparkPlanner::plan);

        self.forget(work);
        self.launch_count = launches.len();
        self.last_spark_seconds = launches.iter().fold(0.0, |latest: f64, launch| {
            latest.max(launch.seconds + launch.cooling_seconds * SparkLaunch::LIFE_PER_COOLING)
        });

        if let Some(trace) = trace
            && !launches.is_empty()
        {
            work.push(EffectWork::SparksLoad { launches, ambient_kelvin: trace.ambient_kelvin });
        }

        self.restart(work);
    }

    pub(crate) fn rewind_to(&mut self, elapsed_seconds: f64, work: &mut Vec<EffectWork>) {
        if self.launch_count > 0 && elapsed_seconds < self.simulated_seconds - Self::STEP_TOLERANCE_SECONDS {
            self.restart(work);
        }
    }

    pub(crate) fn ride(&mut self, seconds: f64, work: &mut Vec<EffectWork>) {
        self.rode_since_shown = self.step_to(seconds, true, work) > 0 || self.rode_since_shown;
    }

    pub(crate) fn keep(&mut self, seconds: f64, work: &mut Vec<EffectWork>) {
        if self.launch_count == 0
            || seconds > self.last_spark_seconds
            || (self.simulated_seconds - seconds).abs() > Self::STEP_TOLERANCE_SECONDS
        {
            return;
        }

        self.kept_seconds.retain(|kept| (kept - seconds).abs() > Self::STEP_TOLERANCE_SECONDS);
        self.kept_seconds.push(seconds);
        work.push(EffectWork::SparksKeep(seconds));
    }

    pub(crate) fn resume(&mut self, seconds: f64, work: &mut Vec<EffectWork>) {
        let kept = self.kept_seconds.iter().any(|kept| (kept - seconds).abs() <= Self::STEP_TOLERANCE_SECONDS);

        if kept {
            work.push(EffectWork::SparksResume(seconds));
        }

        if kept || seconds > self.last_spark_seconds {
            self.simulated_seconds = seconds;
            self.rode_since_shown = true;
        }
    }

    pub(crate) fn forget(&mut self, work: &mut Vec<EffectWork>) {
        self.kept_seconds.clear();
        work.push(EffectWork::SparksForget);
    }

    pub(crate) fn set_elapsed(
        &mut self,
        elapsed_seconds: f64,
        airflow_seconds: Option<f64>,
        work: &mut Vec<EffectWork>,
    ) -> bool {
        let reachable_seconds = airflow_seconds.map_or(elapsed_seconds, |airflow| elapsed_seconds.min(airflow));
        let stepped = self.step_to(reachable_seconds, airflow_seconds.is_some(), work) > 0 || self.rode_since_shown;

        self.rode_since_shown = false;

        if stepped {
            self.show(work);
        }

        stepped
    }

    pub(crate) fn set_budget(&mut self, budget_scale: f64, work: &mut Vec<EffectWork>) {
        self.budget_scale = budget_scale;

        if self.launch_count > 0 {
            self.show(work);
        }
    }

    fn step_to(&mut self, seconds: f64, airflow: bool, work: &mut Vec<EffectWork>) -> usize {
        let target_seconds = seconds.min(self.last_spark_seconds + Self::STEP_SECONDS);
        let mut steps = 0;

        while self.launch_count > 0
            && self.simulated_seconds + Self::STEP_SECONDS <= target_seconds + Self::STEP_TOLERANCE_SECONDS
            && steps < Self::MAX_STEPS_PER_FRAME
        {
            self.simulated_seconds += Self::STEP_SECONDS;
            work.push(EffectWork::SparksStep {
                seconds: self.simulated_seconds,
                step_seconds: Self::STEP_SECONDS,
                airflow,
            });
            steps += 1;
        }

        steps
    }

    fn restart(&mut self, work: &mut Vec<EffectWork>) {
        self.simulated_seconds = 0.0;

        if self.launch_count == 0 {
            work.push(EffectWork::SparksHide);

            return;
        }

        work.push(EffectWork::SparksReset);
        self.show(work);
    }

    fn show(&mut self, work: &mut Vec<EffectWork>) {
        if self.simulated_seconds > self.last_spark_seconds {
            work.push(EffectWork::SparksHide);

            return;
        }

        let count = js_round(self.launch_count as f64 * self.budget_scale).max(1.0);

        work.push(EffectWork::SparksShow(count as u32));
    }
}
