#[derive(Default)]
pub struct FixedStep {
    accumulator: f64,
}

impl FixedStep {
    pub const SECONDS: f64 = 1.0 / 60.0;
    const MAX_STEPS: u32 = 5;

    pub fn advance(&mut self, delta_seconds: f64) -> u32 {
        let mut steps = 0;

        self.accumulator += delta_seconds;

        while self.accumulator >= Self::SECONDS && steps < Self::MAX_STEPS {
            self.accumulator -= Self::SECONDS;
            steps += 1;
        }

        if steps == Self::MAX_STEPS {
            self.accumulator = 0.0;
        }

        steps
    }

    pub fn remainder_seconds(&self) -> f64 {
        self.accumulator
    }
}
