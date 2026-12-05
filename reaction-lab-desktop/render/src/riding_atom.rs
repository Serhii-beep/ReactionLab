use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct RidingAtom {
    pub(crate) atom: usize,
    pub(crate) rest: DVec3,
}
