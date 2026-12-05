use glam::DVec3;

use crate::bench_bounds::BenchBounds;

#[derive(Clone, Copy)]
pub(crate) struct TargetFence {
    min: DVec3,
    max: DVec3,
}

impl TargetFence {
    pub(crate) const OPEN: Self = Self { min: DVec3::NEG_INFINITY, max: DVec3::INFINITY };
    const MARGIN: f64 = 8.0;
    const FRICTION: f64 = 0.2;

    pub(crate) fn around(bounds: &BenchBounds, fallback_center: DVec3) -> Self {
        let (min, max) = if bounds.is_empty() { (fallback_center, fallback_center) } else { (bounds.min, bounds.max) };
        let mut min = min - Self::MARGIN;

        min.y = min.y.max(0.0);

        Self { min, max: max + Self::MARGIN }
    }

    pub(crate) fn clamp(&self, point: DVec3) -> DVec3 {
        DVec3::new(
            self.min.x.max(self.max.x.min(point.x)),
            self.min.y.max(self.max.y.min(point.y)),
            self.min.z.max(self.max.z.min(point.z)),
        )
    }

    pub(crate) fn enclose(&self, position: DVec3, offset: DVec3) -> DVec3 {
        let offset_length_squared = offset.length_squared();

        if offset_length_squared == 0.0 {
            return position;
        }

        let position = self.clamp(position);
        let moved = offset + position;
        let correction = self.clamp(moved) - moved;
        let correction_length_squared = correction.length_squared();

        if correction_length_squared == 0.0 {
            return position + offset;
        }

        if correction_length_squared == offset_length_squared {
            return position;
        }

        let offset_factor = 1.0 + Self::FRICTION * correction_length_squared / offset.dot(correction);

        position + offset * offset_factor + correction * (1.0 - Self::FRICTION)
    }
}
