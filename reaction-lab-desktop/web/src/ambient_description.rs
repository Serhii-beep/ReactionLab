use std::collections::HashMap;

use reaction_lab_render::BenchAmbient;
use serde::Deserialize;

use crate::phase_name::PhaseName;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AmbientDescription {
    kelvin: f64,
    phase_by_substance_id: HashMap<String, PhaseName>,
}

impl From<AmbientDescription> for BenchAmbient {
    fn from(ambient: AmbientDescription) -> Self {
        Self {
            kelvin: ambient.kelvin,
            phase_by_substance_id: ambient
                .phase_by_substance_id
                .into_iter()
                .map(|(substance_id, phase)| (substance_id, phase.into()))
                .collect(),
        }
    }
}
