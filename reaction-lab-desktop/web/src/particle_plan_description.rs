use reaction_lab_render::ParticlePlan;
use serde::Deserialize;

use crate::rgb_description::RgbDescription;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParticlePlanDescription {
    substance_ids: Vec<String>,
    seed_symbol: Option<String>,
    albedo: RgbDescription,
    loading: f64,
}

impl From<ParticlePlanDescription> for ParticlePlan {
    fn from(plan: ParticlePlanDescription) -> Self {
        Self {
            substance_ids: plan.substance_ids,
            seed_symbol: plan.seed_symbol,
            albedo: plan.albedo.into(),
            loading: plan.loading,
        }
    }
}
