#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MissingReactant {
    pub(crate) substance_id: String,
    pub(crate) formula: String,
    pub(crate) name: String,
    pub(crate) required: u32,
    pub(crate) available: u32,
}
