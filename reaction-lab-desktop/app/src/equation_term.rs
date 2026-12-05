use crate::matter_state::MatterState;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EquationTerm {
    pub(crate) formula: String,
    pub(crate) coefficient: u32,
    pub(crate) state: Option<MatterState>,
}
