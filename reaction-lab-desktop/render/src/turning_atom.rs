use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct TurningAtom {
    pub(crate) recording_index: usize,
    pub(crate) rest: DVec3,
}
