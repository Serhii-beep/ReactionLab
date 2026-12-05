use glam::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SymmetryAxisGuide {
    pub direction: DVec3,
    pub order: u32,
}
