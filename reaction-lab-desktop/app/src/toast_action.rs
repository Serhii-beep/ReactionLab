use crate::button_variant::ButtonVariant;
use crate::lab_message::LabMessage;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ToastAction {
    pub(crate) name: &'static str,
    pub(crate) label: String,
    pub(crate) variant: ButtonVariant,
    pub(crate) message: LabMessage,
}
