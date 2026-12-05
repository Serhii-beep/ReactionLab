use glam::DVec3;

pub struct PlacedUnit {
    pub id: String,
    pub substance_id: String,
    pub(crate) center: DVec3,
    pub(crate) radius: f64,
}
