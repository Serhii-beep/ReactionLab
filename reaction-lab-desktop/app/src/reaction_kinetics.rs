use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReactionKinetics {
    pub(crate) log10_rate_factor: f64,
    pub(crate) log10_share_over_barrier: f64,
    pub(crate) log10_collision_factor: Option<f64>,
}
