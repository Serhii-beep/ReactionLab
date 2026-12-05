use reaction_lab_render::glam::{DQuat, DVec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SketchAlignment {
    pub(crate) rotation: DQuat,
    pub(crate) from: DVec3,
    pub(crate) onto: DVec3,
}

impl SketchAlignment {
    pub(crate) fn place(&self, position: DVec3) -> DVec3 {
        self.rotation * (position - self.from) + self.onto
    }
}
