use crate::QualityTier;

pub(crate) struct TierPipelines {
    high: wgpu::RenderPipeline,
    medium: wgpu::RenderPipeline,
    low: wgpu::RenderPipeline,
}

impl TierPipelines {
    pub(crate) fn new(create_pipeline: impl Fn(QualityTier) -> wgpu::RenderPipeline) -> Self {
        Self {
            high: create_pipeline(QualityTier::High),
            medium: create_pipeline(QualityTier::Medium),
            low: create_pipeline(QualityTier::Low),
        }
    }

    pub(crate) fn for_tier(&self, tier: QualityTier) -> &wgpu::RenderPipeline {
        match tier {
            QualityTier::High => &self.high,
            QualityTier::Medium => &self.medium,
            QualityTier::Low => &self.low,
        }
    }
}
