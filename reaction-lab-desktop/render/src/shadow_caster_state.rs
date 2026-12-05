use crate::LevelOfDetail;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ShadowCasterState {
    pub(crate) layout_revision: u64,
    pub(crate) detail: LevelOfDetail,
    pub(crate) extent: f64,
}
