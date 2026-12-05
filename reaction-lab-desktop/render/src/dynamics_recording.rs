use glam::DVec3;

use crate::dynamics_schedule::DynamicsSchedule;
use crate::three_math::distance_between;

pub(crate) struct DynamicsRecording {
    pub(crate) frames_per_second: f64,
    pub(crate) frames: Vec<Vec<f32>>,
    pub(crate) schedule: DynamicsSchedule,
}

impl DynamicsRecording {
    pub(crate) fn position_at(&self, atom_index: usize, seconds: f64) -> DVec3 {
        let last = self.frames.len() - 1;
        let frame_position = (seconds.max(0.0) * self.frames_per_second).min(last as f64);
        let lower = frame_position.floor() as usize;
        let upper = (lower + 1).min(last);
        let amount = frame_position - lower as f64;
        let slot = atom_index * 3;
        let (below, above) = (&self.frames[lower], &self.frames[upper]);
        let value = |axis: usize| {
            let start = f64::from(below[slot + axis]);

            start + (f64::from(above[slot + axis]) - start) * amount
        };

        DVec3::new(value(0), value(1), value(2))
    }

    pub(crate) fn reach_at(&self, atom_radii: &[f64], seconds: f64, center: DVec3) -> f64 {
        atom_radii.iter().enumerate().fold(0.0, |reach: f64, (atom_index, radius)| {
            reach.max(distance_between(self.position_at(atom_index, seconds), center) + radius)
        })
    }
}
