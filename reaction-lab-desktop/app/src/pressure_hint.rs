#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PressureHint {
    pub(crate) key: &'static str,
    pub(crate) reactant_gas: u32,
    pub(crate) product_gas: u32,
}
