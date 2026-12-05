#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MaskRegion {
    pub(crate) left: u32,
    pub(crate) top: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) placement_left: i32,
    pub(crate) placement_top: i32,
}
