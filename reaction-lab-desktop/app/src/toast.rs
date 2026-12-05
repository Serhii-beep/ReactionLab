use std::time::Instant;

use crate::toast_tone::ToastTone;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Toast {
    pub(crate) id: u64,
    pub(crate) tone: ToastTone,
    pub(crate) title: String,
    pub(crate) detail: Option<String>,
    pub(crate) expires_at: Option<Instant>,
}
