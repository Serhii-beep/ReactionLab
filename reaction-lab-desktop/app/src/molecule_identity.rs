#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct MoleculeIdentity {
    pub(crate) saved_id: Option<String>,
    pub(crate) name: String,
}
