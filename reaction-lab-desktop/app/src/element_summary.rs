use serde::Deserialize;

use crate::element_category::ElementCategory;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ElementSummary {
    pub(crate) id: String,
    pub(crate) atomic_number: u32,
    pub(crate) symbol: String,
    pub(crate) name: String,
    pub(crate) mass: f64,
    pub(crate) category: ElementCategory,
    pub(crate) period: u32,
    pub(crate) group: Option<u32>,
    pub(crate) display_color: String,
    pub(crate) electronegativity: Option<f64>,
    pub(crate) covalent_radius_picometers: Option<f64>,
    pub(crate) melting_point_kelvin: Option<f64>,
    pub(crate) boiling_point_kelvin: Option<f64>,
}
