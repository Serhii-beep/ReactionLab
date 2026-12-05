use glam::DVec3;

use crate::carried_bond::CarriedBond;

#[derive(Clone, Debug)]
pub(crate) struct StandInFlight {
    pub(crate) atoms: Vec<usize>,
    pub(crate) bonds: Vec<CarriedBond>,
    pub(crate) rests: Vec<DVec3>,
    pub(crate) rest_radii: Vec<f64>,
    pub(crate) rest_center: DVec3,
    pub(crate) start: DVec3,
    pub(crate) control: DVec3,
    pub(crate) appear_seconds: f64,
    pub(crate) arrival_seconds: f64,
    pub(crate) bob_phase: f64,
}
