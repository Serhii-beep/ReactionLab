use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct MirrorPlaneDescription {
    pub(crate) normal: Vec<f64>,
}
