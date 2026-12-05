use glam::DVec3;

#[derive(Clone, Debug)]
pub(crate) struct GatheringSlot {
    pub(crate) unit_id: String,
    pub(crate) radius: f64,
    pub(crate) offset: DVec3,
}
