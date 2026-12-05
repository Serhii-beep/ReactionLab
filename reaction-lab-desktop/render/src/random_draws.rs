use std::f64::consts::PI;

use crate::seeded_random::SeededRandom;

pub(crate) struct RandomDraws {
    source: SeededRandom,
    spare: Option<f64>,
}

impl RandomDraws {
    const SMALLEST_UNIFORM: f64 = 1e-12;

    pub(crate) fn new(seed: &str) -> Self {
        Self { source: SeededRandom::new(seed), spare: None }
    }

    pub(crate) fn uniform(&mut self) -> f64 {
        self.source.next_uniform()
    }

    pub(crate) fn standard_normal(&mut self) -> f64 {
        if let Some(deviate) = self.spare.take() {
            return deviate;
        }

        let radius = (-2.0 * self.uniform().max(Self::SMALLEST_UNIFORM).ln()).sqrt();
        let angle = 2.0 * PI * self.uniform();

        self.spare = Some(radius * angle.sin());

        radius * angle.cos()
    }
}
