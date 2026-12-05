use crate::{LevelOfDetail, QualityTier};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QualityLevel {
    pub name: &'static str,
    pub tier: QualityTier,
    pub resolution_scale: f64,
    pub detail_ceiling: LevelOfDetail,
}
