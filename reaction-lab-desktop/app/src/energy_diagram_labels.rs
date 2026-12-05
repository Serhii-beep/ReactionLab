use crate::label_placement::LabelPlacement;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EnergyDiagramLabels {
    pub(crate) reactants: LabelPlacement,
    pub(crate) reactants_below_level: bool,
    pub(crate) products: LabelPlacement,
    pub(crate) peak: LabelPlacement,
    pub(crate) enthalpy: LabelPlacement,
    pub(crate) enthalpy_beside_arrow: bool,
    pub(crate) bonds_break: LabelPlacement,
    pub(crate) bonds_form: LabelPlacement,
}
