use std::sync::Arc;

use crate::playback_clock::PlaybackClock;
use crate::{DirectorStatus, ReactionScript};

pub struct ReactionDirector {
    clock: PlaybackClock,
    running_script: Option<Arc<ReactionScript>>,
    current_status: DirectorStatus,
    moved_since_render: bool,
    sought_since_shown: bool,
    last_shown_seconds: f64,
    finished_for_seconds: f64,
    finish_pending: bool,
}

impl Default for ReactionDirector {
    fn default() -> Self {
        Self {
            clock: PlaybackClock::default(),
            running_script: None,
            current_status: DirectorStatus::Idle,
            moved_since_render: false,
            sought_since_shown: false,
            last_shown_seconds: 0.0,
            finished_for_seconds: 0.0,
            finish_pending: false,
        }
    }
}

impl ReactionDirector {
    const SHOWN_FRAME_SPACING_SECONDS: f64 = 0.0075;

    pub fn script(&self) -> Option<&Arc<ReactionScript>> {
        self.running_script.as_ref()
    }

    pub fn status(&self) -> DirectorStatus {
        self.current_status
    }

    pub fn elapsed_seconds(&self) -> f64 {
        self.clock.elapsed_seconds()
    }

    pub fn shown_seconds(&self) -> f64 {
        self.last_shown_seconds
    }

    pub fn seconds_since_finish(&self) -> f64 {
        self.finished_for_seconds
    }

    pub fn take_finished(&mut self) -> bool {
        std::mem::take(&mut self.finish_pending)
    }

    pub fn start(&mut self, script: Arc<ReactionScript>) {
        self.clock.reset(script.duration_seconds);
        self.running_script = Some(script);
        self.current_status = DirectorStatus::Playing;
        self.moved_since_render = true;
        self.last_shown_seconds = 0.0;
        self.finished_for_seconds = 0.0;
    }

    pub fn pause(&mut self) {
        if self.current_status == DirectorStatus::Playing {
            self.current_status = DirectorStatus::Paused;
        }
    }

    pub fn resume(&mut self) {
        if self.current_status == DirectorStatus::Paused {
            self.current_status = DirectorStatus::Playing;
        }
    }

    pub fn seek(&mut self, seconds: f64) {
        if self.running_script.is_none() {
            return;
        }

        self.clock.seek(seconds);
        self.moved_since_render = true;
        self.sought_since_shown = true;
        self.finished_for_seconds = 0.0;

        if self.clock.at_end() {
            self.finish();
        } else if self.current_status == DirectorStatus::Finished {
            self.current_status = DirectorStatus::Paused;
        }
    }

    pub fn advance(&mut self, step_seconds: f64) {
        if self.current_status == DirectorStatus::Finished {
            self.finished_for_seconds += step_seconds;

            return;
        }

        if self.current_status != DirectorStatus::Playing {
            return;
        }

        self.clock.advance(step_seconds);
        self.moved_since_render = true;

        if self.clock.at_end() {
            self.finish();
        }
    }

    pub fn stop(&mut self) {
        self.running_script = None;
        self.current_status = DirectorStatus::Idle;
        self.clock.reset(0.0);
        self.moved_since_render = true;
        self.last_shown_seconds = 0.0;
        self.finished_for_seconds = 0.0;
    }

    pub(crate) fn take_shown_seconds(&mut self, step_remainder_seconds: f64) -> Option<f64> {
        let moved = std::mem::take(&mut self.moved_since_render);

        if self.current_status != DirectorStatus::Playing {
            return moved.then(|| self.mark_shown(self.clock.elapsed_seconds()));
        }

        let seconds = (self.clock.elapsed_seconds() + step_remainder_seconds).min(self.clock.duration_seconds());

        (self.sought_since_shown || seconds - self.last_shown_seconds >= Self::SHOWN_FRAME_SPACING_SECONDS)
            .then(|| self.mark_shown(seconds))
    }

    fn mark_shown(&mut self, seconds: f64) -> f64 {
        self.last_shown_seconds = seconds;
        self.sought_since_shown = false;

        seconds
    }

    fn finish(&mut self) {
        if self.current_status == DirectorStatus::Finished {
            return;
        }

        self.current_status = DirectorStatus::Finished;
        self.finish_pending = true;
    }
}
