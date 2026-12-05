use crate::QualityTier;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GasTier {
    pub(crate) voxels_per_side: u32,
    pub(crate) step_seconds: f64,
    pub(crate) snapshot_count: usize,
}

impl GasTier {
    pub(crate) fn of(tier: QualityTier) -> Self {
        match tier {
            QualityTier::High => Self { voxels_per_side: 128, step_seconds: 1.0 / 60.0, snapshot_count: 4 },
            QualityTier::Medium => Self { voxels_per_side: 64, step_seconds: 1.0 / 30.0, snapshot_count: 0 },
            QualityTier::Low => Self { voxels_per_side: 0, step_seconds: 1.0 / 30.0, snapshot_count: 0 },
        }
    }
}
