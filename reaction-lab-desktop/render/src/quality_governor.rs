use crate::{LevelOfDetail, QualityLevel, QualityTier};

pub struct QualityGovernor {
    level_index: usize,
    window_seconds: f64,
    window_frames: u32,
    window_missed: u32,
    calm_windows: u32,
    cooldown_windows: u32,
    patience_windows: f64,
    last_interval_seconds: f64,
}

impl Default for QualityGovernor {
    fn default() -> Self {
        Self {
            level_index: 0,
            window_seconds: 0.0,
            window_frames: 0,
            window_missed: 0,
            calm_windows: 0,
            cooldown_windows: Self::COOLDOWN_WINDOWS,
            patience_windows: Self::INITIAL_PATIENCE_WINDOWS,
            last_interval_seconds: 0.0,
        }
    }
}

impl QualityGovernor {
    pub const LADDER: [QualityLevel; 7] = [
        QualityLevel {
            name: "high",
            tier: QualityTier::High,
            resolution_scale: 1.0,
            detail_ceiling: LevelOfDetail::High,
        },
        QualityLevel {
            name: "high 80%",
            tier: QualityTier::High,
            resolution_scale: 0.8,
            detail_ceiling: LevelOfDetail::High,
        },
        QualityLevel {
            name: "medium",
            tier: QualityTier::Medium,
            resolution_scale: 1.0,
            detail_ceiling: LevelOfDetail::High,
        },
        QualityLevel {
            name: "medium 75%",
            tier: QualityTier::Medium,
            resolution_scale: 0.75,
            detail_ceiling: LevelOfDetail::Medium,
        },
        QualityLevel {
            name: "low",
            tier: QualityTier::Low,
            resolution_scale: 1.0,
            detail_ceiling: LevelOfDetail::Medium,
        },
        QualityLevel {
            name: "low 75%",
            tier: QualityTier::Low,
            resolution_scale: 0.75,
            detail_ceiling: LevelOfDetail::Medium,
        },
        QualityLevel {
            name: "low 50%",
            tier: QualityTier::Low,
            resolution_scale: 0.5,
            detail_ceiling: LevelOfDetail::Low,
        },
    ];

    const TARGET_INTERVAL_SECONDS: f64 = 1.0 / 60.0;
    const MISSED_FACTOR: f64 = 1.5;
    const WINDOW_SECONDS: f64 = 1.0;
    const MIN_FRAMES_PER_WINDOW: u32 = 20;
    const STEP_DOWN_MISSED_RATIO: f64 = 0.2;
    const STEP_UP_MISSED_RATIO: f64 = 0.02;
    const INITIAL_PATIENCE_WINDOWS: f64 = 5.0;
    const MAX_PATIENCE_WINDOWS: f64 = 60.0;
    const COOLDOWN_WINDOWS: u32 = 2;

    pub fn level(&self) -> QualityLevel {
        Self::LADDER[self.level_index]
    }

    pub fn last_interval_seconds(&self) -> f64 {
        self.last_interval_seconds
    }

    pub fn sample(&mut self, interval_seconds: f64) -> Option<QualityLevel> {
        if interval_seconds <= 0.0 {
            return None;
        }

        self.last_interval_seconds = interval_seconds;
        self.window_seconds += interval_seconds;
        self.window_frames += 1;

        if interval_seconds > Self::TARGET_INTERVAL_SECONDS * Self::MISSED_FACTOR {
            self.window_missed += 1;
        }

        if self.window_seconds >= Self::WINDOW_SECONDS { self.evaluate() } else { None }
    }

    fn evaluate(&mut self) -> Option<QualityLevel> {
        let window_frames = self.window_frames;
        let window_missed = self.window_missed;

        self.reset_window();

        if window_frames < Self::MIN_FRAMES_PER_WINDOW {
            return None;
        }

        if self.cooldown_windows > 0 {
            self.cooldown_windows -= 1;

            return None;
        }

        let missed_ratio = f64::from(window_missed) / f64::from(window_frames);

        if missed_ratio > Self::STEP_DOWN_MISSED_RATIO {
            self.step_down()
        } else if missed_ratio < Self::STEP_UP_MISSED_RATIO {
            self.step_up_when_patient()
        } else {
            self.calm_windows = 0;

            None
        }
    }

    fn step_down(&mut self) -> Option<QualityLevel> {
        self.calm_windows = 0;
        self.patience_windows = (self.patience_windows * 2.0).min(Self::MAX_PATIENCE_WINDOWS);

        (self.level_index < Self::LADDER.len() - 1).then(|| self.apply(self.level_index + 1))
    }

    fn step_up_when_patient(&mut self) -> Option<QualityLevel> {
        self.calm_windows += 1;

        if f64::from(self.calm_windows) < self.patience_windows || self.level_index == 0 {
            return None;
        }

        self.calm_windows = 0;

        let level = self.apply(self.level_index - 1);

        self.patience_windows = Self::INITIAL_PATIENCE_WINDOWS.max(self.patience_windows / 2.0);

        Some(level)
    }

    fn apply(&mut self, level_index: usize) -> QualityLevel {
        self.level_index = level_index;
        self.reset_window();
        self.cooldown_windows = Self::COOLDOWN_WINDOWS;

        self.level()
    }

    fn reset_window(&mut self) {
        self.window_seconds = 0.0;
        self.window_frames = 0;
        self.window_missed = 0;
    }
}
