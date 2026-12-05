use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct RotationAxisDescription {
    pub(crate) direction: Vec<f64>,
    pub(crate) order: u32,
}
