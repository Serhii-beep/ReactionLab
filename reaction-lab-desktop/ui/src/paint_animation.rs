use std::time::Instant;

use crate::paint_target::PaintTarget;
use crate::transition::Transition;

#[derive(Clone, Copy, Debug)]
pub(crate) struct PaintAnimation {
    pub(crate) from: PaintTarget,
    pub(crate) to: PaintTarget,
    pub(crate) started: Instant,
    pub(crate) transition: Transition,
}

impl PaintAnimation {
    pub(crate) fn value_at(&self, now: Instant) -> PaintTarget {
        if self.finished_at(now) {
            return self.to;
        }

        let progress = (now.duration_since(self.started).as_secs_f32() - self.transition.delay_seconds)
            / self.transition.seconds.max(f32::EPSILON);

        self.from.mixed(self.to, self.transition.eased(progress.clamp(0.0, 1.0)))
    }

    pub(crate) fn finished_at(&self, now: Instant) -> bool {
        now.duration_since(self.started).as_secs_f32()
            >= self.transition.delay_seconds + self.transition.seconds.max(0.0)
    }
}
