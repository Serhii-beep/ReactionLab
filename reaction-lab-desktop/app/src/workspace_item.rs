use crate::substance_summary::SubstanceSummary;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WorkspaceItem {
    pub(crate) substance: SubstanceSummary,
    pub(crate) count: u32,
}
