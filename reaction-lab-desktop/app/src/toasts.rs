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
        let transient = tone != ToastTone::Danger && !sticky;
        let expires_at = transient.then(|| Instant::now() + Duration::from_secs(Self::LIFETIME_SECONDS));

        self.push(Toast { expires_at, ..Toast::notice(tone, title, detail) })
    }

    pub(crate) fn put(&mut self, existing: Option<u64>, toast: Toast) -> u64 {
        if let Some(slot) = existing.and_then(|id| self.items.iter_mut().find(|item| item.id == id)) {
            let id = slot.id;

            *slot = Toast { id, expires_at: None, ..toast };

            return id;
        }

        self.push(Toast { expires_at: None, ..toast })
    }

    pub(crate) fn contains(&self, id: u64) -> bool {
        self.items.iter().any(|item| item.id == id)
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

    fn push(&mut self, toast: Toast) -> u64 {
        self.last_id += 1;

        if self.items.len() + 1 > Self::MAX_VISIBLE {
            let discarded = self.items.iter().position(|item| item.expires_at.is_some()).unwrap_or(0);

            self.items.remove(discarded);
        }

        self.items.push(Toast { id: self.last_id, ..toast });

        self.last_id
    }
}
