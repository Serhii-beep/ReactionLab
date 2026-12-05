use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct UnitTravelPlan {
    pub(crate) from_shift: DVec3,
    pub(crate) to_shift: DVec3,
}
