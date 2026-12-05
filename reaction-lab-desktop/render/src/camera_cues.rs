use std::sync::Arc;

use glam::DVec3;

use crate::bench_bounds::BenchBounds;
use crate::bounding_sphere::BoundingSphere;
use crate::dynamics_recording::DynamicsRecording;

#[derive(Clone)]
pub(crate) struct CameraCues {
    pub(crate) gathered: BoundingSphere,
    pub(crate) final_bounds: BenchBounds,
    pub(crate) release_seconds: f64,
    pub(crate) shown_enthalpy_kilojoules_per_mole: f64,
    pub(crate) atom_radii: Vec<f64>,
    pub(crate) recording: Arc<DynamicsRecording>,
}

impl CameraCues {
    pub(crate) fn reach_at(&self, seconds: f64, center: DVec3) -> f64 {
        self.recording.reach_at(&self.atom_radii, seconds, center)
    }
}
