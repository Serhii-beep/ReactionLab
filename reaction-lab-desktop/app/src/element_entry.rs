use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub(crate) struct ElementEntry {
    pub(crate) symbol: String,
    pub(crate) mass: f64,
    pub(crate) period: u32,
}
