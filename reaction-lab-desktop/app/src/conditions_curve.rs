use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConditionsCurve {
    pub(crate) kelvins: Vec<f64>,
    pub(crate) conversions: Option<Vec<Option<f64>>>,
    pub(crate) conversions_at_tenfold_pressure: Option<Vec<Option<f64>>>,
    pub(crate) conversions_at_tenth_pressure: Option<Vec<Option<f64>>>,
    pub(crate) log10_shares_over_barrier: Option<Vec<f64>>,
}
