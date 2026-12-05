use std::time::{Duration, Instant};

use crate::toast::Toast;
use crate::toast_tone::ToastTone;

pub(crate) struct Toasts {
    items: Vec<Toast>,
    last_id: u64,
}

impl Toasts {
    const MAX_VISIBLE: usize = 4;
    const LIFETIME_SECONDS: u64 = 5;

    pub(crate) fn new() -> Self {
        Self { items: Vec::new(), last_id: 0 }
    }

    pub(crate) fn items(&self) -> &[Toast] {
        &self.items
    }

    pub(crate) fn show(&mut self, tone: ToastTone, title: String, detail: Option<String>, sticky: bool) -> u64 {
        self.last_id += 1;

        let transient = tone != ToastTone::Danger && !sticky;
        let toast = Toast {
            id: self.last_id,
            tone,
            title,
            detail,
            expires_at: transient.then(|| Instant::now() + Duration::from_secs(Self::LIFETIME_SECONDS)),
        };

        if self.items.len() + 1 > Self::MAX_VISIBLE {
            let discarded = self.items.iter().position(|item| item.expires_at.is_some()).unwrap_or(0);

            self.items.remove(discarded);
        }

        self.items.push(toast);

        self.last_id
    }

    pub(crate) fn dismiss(&mut self, id: u64) {
        self.items.retain(|item| item.id != id);
    }

    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        self.items.iter().filter_map(|item| item.expires_at).min()
    }

    pub(crate) fn expire(&mut self, now: Instant) -> bool {
        let before = self.items.len();

        self.items.retain(|item| item.expires_at.is_none_or(|due| due > now));

        self.items.len() != before
    }
}
