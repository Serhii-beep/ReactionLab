use std::collections::HashMap;

use crate::conditions_verdict::ConditionsVerdict;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VerdictBatch {
    pub(crate) kelvin: f64,
    pub(crate) kilopascals: f64,
    pub(crate) verdicts: HashMap<String, ConditionsVerdict>,
}
