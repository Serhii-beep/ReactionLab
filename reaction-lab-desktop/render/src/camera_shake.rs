use glam::DVec3;

use crate::shake_wave::ShakeWave;

pub(crate) struct CameraShake {
    start_seconds: f64,
    strength: f64,
    end_seconds: f64,
}

impl CameraShake {
    const DECAY_SECONDS: f64 = 0.32;
    const ONSET_SECONDS: f64 = 0.02;
    const SHAKE_SECONDS: f64 = 1.6;
    const BASE_STRENGTH: f64 = 0.004;
    const RELEASE_STRENGTH: f64 = 0.018;
    const FULL_RELEASE_KILOJOULES_PER_MOLE: f64 = 600.0;

    pub(crate) fn new(start_seconds: f64, run_end_seconds: f64, enthalpy_kilojoules_per_mole: f64) -> Self {
        let release = (-enthalpy_kilojoules_per_mole / Self::FULL_RELEASE_KILOJOULES_PER_MOLE).min(1.0);

        Self {
            start_seconds,
            strength: if enthalpy_kilojoules_per_mole < 0.0 {
                Self::BASE_STRENGTH + Self::RELEASE_STRENGTH * release
            } else {
                0.0
            },
            end_seconds: (start_seconds + Self::SHAKE_SECONDS).min(run_end_seconds),
        }
    }

    pub(crate) fn offset_at(&self, seconds: f64, camera_distance: f64) -> DVec3 {
        let since_seconds = seconds - self.start_seconds;

        if self.strength == 0.0 || since_seconds <= 0.0 || seconds >= self.end_seconds {
            return DVec3::ZERO;
        }

        let envelope = self.strength
            * camera_distance
            * (-since_seconds / Self::DECAY_SECONDS).exp()
            * (since_seconds / Self::ONSET_SECONDS).min(1.0);

        DVec3::new(
            ShakeWave::sum_at(&ShakeWave::ALONG_X, since_seconds),
            ShakeWave::sum_at(&ShakeWave::ALONG_Y, since_seconds),
            ShakeWave::sum_at(&ShakeWave::ALONG_Z, since_seconds),
        ) * envelope
    }
}
