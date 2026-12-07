use reaction_lab_render::PrecipitatePlan;
use serde::Deserialize;

use crate::unit_description::UnitDescription;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PrecipitatePlanDescription {
    substance_id: String,
    stand_ins: Vec<UnitDescription>,
}

impl From<PrecipitatePlanDescription> for PrecipitatePlan {
    fn from(plan: PrecipitatePlanDescription) -> Self {
        Self { substance_id: plan.substance_id, stand_ins: plan.stand_ins.into_iter().map(Into::into).collect() }
    }
}
