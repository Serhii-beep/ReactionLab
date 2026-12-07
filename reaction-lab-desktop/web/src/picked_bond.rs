use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PickedBond {
    pub(crate) unit_id: String,
    pub(crate) from_index: usize,
    pub(crate) to_index: usize,
}
