use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PickedAtom {
    pub(crate) unit_id: String,
    pub(crate) substance_id: String,
    pub(crate) atom_index: usize,
}
