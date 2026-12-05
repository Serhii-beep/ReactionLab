#[derive(Default)]
pub(crate) struct PlaybackClock {
    duration: f64,
    elapsed: f64,
}

impl PlaybackClock {
    pub(crate) fn duration_seconds(&self) -> f64 {
        self.duration
    }

    pub(crate) fn elapsed_seconds(&self) -> f64 {
        self.elapsed
    }

    pub(crate) fn at_end(&self) -> bool {
        self.elapsed >= self.duration
    }

    pub(crate) fn reset(&mut self, duration_seconds: f64) {
        self.duration = duration_seconds.max(0.0);
        self.elapsed = 0.0;
    }

    pub(crate) fn advance(&mut self, step_seconds: f64) {
        self.seek(self.elapsed + step_seconds);
    }

    pub(crate) fn seek(&mut self, seconds: f64) {
        self.elapsed = seconds.max(0.0).min(self.duration);
    }
}
