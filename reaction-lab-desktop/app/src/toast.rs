use std::time::Instant;

use crate::toast_action::ToastAction;
use crate::toast_tone::ToastTone;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Toast {
    pub(crate) id: u64,
    pub(crate) tone: ToastTone,
    pub(crate) title: String,
    pub(crate) detail: Option<String>,
    pub(crate) action: Option<ToastAction>,
    pub(crate) progress: Option<f32>,
    pub(crate) dismiss_label: Option<String>,
    pub(crate) expires_at: Option<Instant>,
}

impl Toast {
    pub(crate) fn notice(tone: ToastTone, title: String, detail: Option<String>) -> Self {
        Self { id: 0, tone, title, detail, action: None, progress: None, dismiss_label: None, expires_at: None }
    }

    pub(crate) fn with_action(mut self, action: ToastAction) -> Self {
        self.action = Some(action);

        self
    }

    pub(crate) fn with_progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress.clamp(0.0, 1.0));

        self
    }

    pub(crate) fn with_dismiss_label(mut self, label: String) -> Self {
        self.dismiss_label = Some(label);

        self
    }
}
