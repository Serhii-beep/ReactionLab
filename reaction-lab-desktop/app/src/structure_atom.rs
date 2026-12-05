use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct StructureAtom {
    pub(crate) symbol: String,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) z: f64,
}
