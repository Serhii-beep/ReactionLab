use glam::DVec3;

use crate::molecule::Molecule;

pub(crate) struct LandingProduct {
    pub(crate) molecule: Molecule,
    pub(crate) rest_center: DVec3,
    pub(crate) rest_shape: Vec<DVec3>,
    pub(crate) hop_height: f64,
}
