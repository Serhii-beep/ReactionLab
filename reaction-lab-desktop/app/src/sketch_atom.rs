use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SketchAtom {
    pub(crate) key: u64,
    pub(crate) symbol: String,
    pub(crate) formal_charge: Option<i32>,
}
