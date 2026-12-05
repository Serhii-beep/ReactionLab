use reaction_lab_ui::PathStep;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct EnergyDiagramPaths {
    pub(crate) axes: Vec<PathStep>,
    pub(crate) axis_heads: Vec<PathStep>,
    pub(crate) phase_guides: Vec<PathStep>,
    pub(crate) reactant_level: Vec<PathStep>,
    pub(crate) catalog_curve: Vec<PathStep>,
    pub(crate) missing_barrier_curve: Vec<PathStep>,
    pub(crate) activation_arrow: Vec<PathStep>,
    pub(crate) enthalpy_arrow: Vec<PathStep>,
    pub(crate) break_marks: Vec<PathStep>,
}
