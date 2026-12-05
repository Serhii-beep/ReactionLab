use glam::DVec3;

use crate::camera_key::CameraKey;
use crate::spherical::Spherical;

pub(crate) struct CameraPath {
    keys: Vec<CameraKey>,
    pub(crate) nearest_framed_radius: f64,
}

impl CameraPath {
    const MONOTONE_SLOPE_LIMIT: f64 = 3.0;
    const TARGET_X: usize = 0;
    const TARGET_Y: usize = 1;
    const TARGET_Z: usize = 2;
    const FRAMED_RADIUS: usize = 3;
    const POLAR: usize = 4;
    const AZIMUTH: usize = 5;

    pub(crate) fn new(keys: Vec<CameraKey>) -> Self {
        let nearest_framed_radius = keys.iter().fold(f64::INFINITY, |nearest, key| nearest.min(key.framed_radius));

        Self { keys, nearest_framed_radius }
    }

    pub(crate) fn sample_at(&self, seconds: f64) -> (DVec3, Spherical) {
        let index = self.segment_index_at(seconds);
        let start = &self.keys[index];
        let end = &self.keys[index + 1];
        let progress = ((seconds - start.seconds) / (end.seconds - start.seconds)).clamp(0.0, 1.0);
        let value_of = |channel: usize| self.hermite_at(index, progress, channel);

        (
            DVec3::new(value_of(Self::TARGET_X), value_of(Self::TARGET_Y), value_of(Self::TARGET_Z)),
            Spherical {
                radius: value_of(Self::FRAMED_RADIUS),
                phi: value_of(Self::POLAR),
                theta: value_of(Self::AZIMUTH),
            },
        )
    }

    fn segment_index_at(&self, seconds: f64) -> usize {
        let mut index = 0;

        while index < self.keys.len() - 2 && seconds > self.keys[index + 1].seconds {
            index += 1;
        }

        index
    }

    fn hermite_at(&self, index: usize, progress: f64, channel: usize) -> f64 {
        let start = &self.keys[index];
        let end = &self.keys[index + 1];
        let span_seconds = end.seconds - start.seconds;
        let squared = progress * progress;
        let cubed = squared * progress;
        let start_weight = 2.0 * cubed - 3.0 * squared + 1.0;
        let start_slope_weight = (cubed - 2.0 * squared + progress) * span_seconds;
        let end_weight = 3.0 * squared - 2.0 * cubed;
        let end_slope_weight = (cubed - squared) * span_seconds;

        start_weight * start.channel(channel)
            + start_slope_weight * self.slope_at(index, channel)
            + end_weight * end.channel(channel)
            + end_slope_weight * self.slope_at(index + 1, channel)
    }

    fn slope_at(&self, index: usize, channel: usize) -> f64 {
        if index == 0 || index == self.keys.len() - 1 {
            return 0.0;
        }

        let before = &self.keys[index - 1];
        let key = &self.keys[index];
        let after = &self.keys[index + 1];
        let slope_before = (key.channel(channel) - before.channel(channel)) / (key.seconds - before.seconds);
        let slope_after = (after.channel(channel) - key.channel(channel)) / (after.seconds - key.seconds);

        if slope_before * slope_after <= 0.0 {
            return 0.0;
        }

        let slope_across = (after.channel(channel) - before.channel(channel)) / (after.seconds - before.seconds);
        let limit = Self::MONOTONE_SLOPE_LIMIT * slope_before.abs().min(slope_after.abs());
        let sign = if slope_across > 0.0 {
            1.0
        } else if slope_across < 0.0 {
            -1.0
        } else {
            0.0
        };

        sign * slope_across.abs().min(limit)
    }
}
