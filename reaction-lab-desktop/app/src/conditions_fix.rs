use crate::conditions_fix_kind::ConditionsFixKind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ConditionsFix {
    pub(crate) kind: ConditionsFixKind,
    pub(crate) kelvin: f64,
}
