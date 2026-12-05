use std::collections::HashMap;

use crate::Phase;
use crate::matter::ROOM_TEMPERATURE_KELVIN;

#[derive(Clone, Debug, PartialEq)]
pub struct BenchAmbient {
    pub kelvin: f64,
    pub phase_by_substance_id: HashMap<String, Phase>,
}

impl BenchAmbient {
    pub fn room() -> Self {
        Self { kelvin: ROOM_TEMPERATURE_KELVIN, phase_by_substance_id: HashMap::new() }
    }
}
