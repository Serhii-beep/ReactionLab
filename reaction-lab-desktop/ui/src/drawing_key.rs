#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct DrawingKey {
    pub(crate) content: u64,
    pub(crate) width: u32,
    pub(crate) height: u32,
}
