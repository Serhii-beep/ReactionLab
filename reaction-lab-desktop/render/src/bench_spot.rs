use crate::bounding_sphere::BoundingSphere;

#[derive(Clone, Debug)]
pub(crate) struct BenchSpot {
    pub(crate) unit_id: String,
    pub(crate) sphere: BoundingSphere,
}
