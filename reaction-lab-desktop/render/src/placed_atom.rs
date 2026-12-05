use glam::DVec3;
use wgpu::Color;

use crate::{IonMembership, Phase};

#[derive(Clone, Debug)]
pub(crate) struct PlacedAtom {
    pub(crate) symbol: String,
    pub(crate) phase: Phase,
    pub(crate) color: Color,
    pub(crate) radius: f64,
    pub(crate) position: DVec3,
    pub(crate) ion: Option<IonMembership>,
    pub(crate) unit_index: usize,
    pub(crate) temperature_kelvin: f64,
}
