use crate::PhaseSpans;
use crate::camera_path::CameraPath;
use crate::camera_shake::CameraShake;

pub(crate) struct RunShot {
    pub(crate) path: CameraPath,
    pub(crate) shake: CameraShake,
    pub(crate) phases: PhaseSpans,
    pub(crate) focus_range: f64,
}
