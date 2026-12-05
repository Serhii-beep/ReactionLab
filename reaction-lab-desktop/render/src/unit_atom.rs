use glam::DVec3;
use wgpu::Color;

use crate::{IonMembership, Phase};

#[derive(Clone, Debug)]
pub struct UnitAtom {
    pub symbol: String,
    pub phase: Phase,
    pub color: Color,
    pub radius: f64,
    pub position: DVec3,
    pub ion: Option<IonMembership>,
}
