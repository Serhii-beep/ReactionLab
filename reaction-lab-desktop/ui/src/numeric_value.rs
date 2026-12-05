#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumericValue {
    pub value: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
}
