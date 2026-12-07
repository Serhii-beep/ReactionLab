use reaction_lab_render::glam::DVec3;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct PointDescription {
    x: f64,
    y: f64,
    z: f64,
}

impl From<PointDescription> for DVec3 {
    fn from(point: PointDescription) -> Self {
        Self::new(point.x, point.y, point.z)
    }
}
