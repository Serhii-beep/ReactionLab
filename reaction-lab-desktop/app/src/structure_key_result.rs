use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct StructureKeyResult {
    pub(crate) key: String,
}
