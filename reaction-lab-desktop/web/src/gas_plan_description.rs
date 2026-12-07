use reaction_lab_render::GasPlan;
use serde::Deserialize;

use crate::gas_look_name::GasLookName;
use crate::particle_plan_description::ParticlePlanDescription;

#[derive(Deserialize)]
pub(crate) struct GasPlanDescription {
    look: GasLookName,
    particles: Option<ParticlePlanDescription>,
}

impl From<GasPlanDescription> for GasPlan {
    fn from(plan: GasPlanDescription) -> Self {
        Self { look: plan.look.into(), particles: plan.particles.map(Into::into) }
    }
}
