use std::time::{Duration, Instant};

#[derive(Default)]
pub struct FrameClock {
    last_tick: Option<Instant>,
    resting: bool,
}

impl FrameClock {
    const LONGEST_FRAME_SECONDS: f64 = 0.25;
    const FALLBACK_REFRESH_SECONDS: f64 = 1.0 / 60.0;

    pub fn tick(&mut self, now: Instant, refresh_interval: Option<Duration>) -> f64 {
        let refresh_seconds = refresh_interval.map(|interval| interval.as_secs_f64());
        let delta_seconds = match self.last_tick {
            None => 0.0,
            Some(_) if self.resting => refresh_seconds.unwrap_or(Self::FALLBACK_REFRESH_SECONDS),
            Some(last_tick) => (now - last_tick).as_secs_f64().max(refresh_seconds.unwrap_or(0.0)),
        };

        self.last_tick = Some(now);
        self.resting = false;

        delta_seconds.min(Self::LONGEST_FRAME_SECONDS)
    }

    pub fn rest(&mut self) {
        self.resting = true;
    }
}
