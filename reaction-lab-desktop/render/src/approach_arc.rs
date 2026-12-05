use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ApproachArc {
    pub(crate) from: DVec3,
    pub(crate) lift: DVec3,
    pub(crate) entry: DVec3,
    pub(crate) to: DVec3,
}

impl ApproachArc {
    const LIFT_SHARE_OF_RISE: f64 = 0.6;
    const LIFT_EXTRA_ANGSTROM: f64 = 0.4;
    const ENTRY_REACH: f64 = 0.6;

    pub(crate) fn of(from: DVec3, to: DVec3, meeting: DVec3) -> Self {
        let entry = to - meeting;

        Self {
            from,
            lift: DVec3::new(
                from.x,
                from.y + Self::LIFT_SHARE_OF_RISE * (to.y - from.y) + Self::LIFT_EXTRA_ANGSTROM,
                from.z,
            ),
            entry: DVec3::new(
                entry.x * Self::ENTRY_REACH + to.x,
                entry.y * Self::ENTRY_REACH + to.y,
                entry.z * Self::ENTRY_REACH + to.z,
            ),
            to,
        }
    }

    pub(crate) fn point_at(&self, travel: f64) -> DVec3 {
        let remaining = 1.0 - travel;

        Self::weighted(
            self,
            remaining * remaining * remaining,
            3.0 * remaining * remaining * travel,
            3.0 * remaining * travel * travel,
            travel * travel * travel,
        )
    }

    pub(crate) fn slope_at(&self, travel: f64) -> DVec3 {
        let remaining = 1.0 - travel;

        Self::weighted(
            self,
            -3.0 * remaining * remaining,
            3.0 * remaining * remaining - 6.0 * remaining * travel,
            6.0 * remaining * travel - 3.0 * travel * travel,
            3.0 * travel * travel,
        )
    }

    fn weighted(&self, from: f64, lift: f64, entry: f64, to: f64) -> DVec3 {
        let mut target = self.from * from;

        target.x += self.lift.x * lift;
        target.y += self.lift.y * lift;
        target.z += self.lift.z * lift;
        target.x += self.entry.x * entry;
        target.y += self.entry.y * entry;
        target.z += self.entry.z * entry;
        target.x += self.to.x * to;
        target.y += self.to.y * to;
        target.z += self.to.z * to;

        target
    }
}
