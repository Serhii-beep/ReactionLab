#[derive(Clone, Copy, Debug)]
pub(crate) struct BathSetting {
    pub(crate) friction_per_second: f64,
    pub(crate) temperature_kelvin: f64,
    pub(crate) keeps_reactant_drift: bool,
}
