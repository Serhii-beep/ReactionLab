use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SketchAtomEntry {
    pub(crate) symbol: String,
    pub(crate) formal_charge: Option<i32>,
}
