use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use velopack::{UpdateInfo, UpdateManager};
use winit::event_loop::EventLoopProxy;

use crate::app_event::AppEvent;
use crate::release_feed_source::ReleaseFeedSource;
use crate::update_check_kind::UpdateCheckKind;
use crate::update_command::UpdateCommand;
use crate::update_locator::UpdateLocator;
use crate::update_offer::UpdateOffer;
use crate::update_reply::UpdateReply;
use crate::update_state::UpdateState;
use crate::update_support::UpdateSupport;
use crate::update_worker::UpdateWorker;

pub(crate) struct Updates {
    commands: Option<Sender<UpdateCommand>>,
    support: UpdateSupport,
    state: UpdateState,
    checking: Option<UpdateCheckKind>,
    checked_at: Option<Instant>,
    next_check: Option<Instant>,
    download_retry: Option<Instant>,
    download_retry_delay: Duration,
    applying: bool,
}

impl Updates {
    const FIRST_CHECK_DELAY: Duration = Duration::from_secs(5);
    const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
    const OFFLINE_RETRY: Duration = Duration::from_secs(60);
    const FAILED_CHECK_RETRY: Duration = Duration::from_secs(10 * 60);
    const FIRST_DOWNLOAD_RETRY: Duration = Duration::from_secs(10 * 60);

    pub(crate) fn start(proxy: &EventLoopProxy<AppEvent>) -> Self {
        let support = UpdateSupport::of_install();
        let (received_bytes, received_receiver) = mpsc::channel();
        let manager = ReleaseFeedSource::new(received_bytes)
            .and_then(|source| UpdateManager::new(source, None, UpdateLocator::config()));
        let (support, manager) = match (support, manager) {
            (UpdateSupport::Updatable, Ok(manager)) => (support, manager),
            (UpdateSupport::Updatable, Err(_)) => return Self::unsupported(UpdateSupport::NotInstalled),
            (unsupported, _) => return Self::unsupported(unsupported),
        };
        let pending = manager.get_update_pending_restart();
        let forwarding = proxy.clone();
        let forwarder = thread::Builder::new().name("update-progress".into()).spawn(move || {
            for bytes in received_receiver {
                if forwarding.send_event(AppEvent::Update(UpdateReply::Received(bytes))).is_err() {
                    return;
                }
            }
        });
        let (commands, receiver) = mpsc::channel();
        let worker = UpdateWorker::new(proxy.clone(), manager);
        let spawned = thread::Builder::new().name("updates".into()).spawn(move || worker.run(&receiver));
        let state = match pending {
            Some(asset) => {
                UpdateState::Ready(UpdateOffer::of(UpdateInfo { TargetFullRelease: asset, ..UpdateInfo::default() }))
            }
            None => UpdateState::Idle,
        };

        Self {
            commands: (spawned.is_ok() && forwarder.is_ok()).then_some(commands),
            support,
            state,
            checking: None,
            checked_at: None,
            next_check: Some(Instant::now() + Self::FIRST_CHECK_DELAY),
            download_retry: None,
            download_retry_delay: Self::FIRST_DOWNLOAD_RETRY,
            applying: false,
        }
    }

    pub(crate) fn support(&self) -> UpdateSupport {
        self.support
    }

    pub(crate) fn state(&self) -> &UpdateState {
        &self.state
    }

    pub(crate) fn checking_manually(&self) -> bool {
        self.checking == Some(UpdateCheckKind::Manual)
    }

    pub(crate) fn checked_at(&self) -> Option<Instant> {
        self.checked_at
    }

    pub(crate) fn applying(&self) -> bool {
        self.applying
    }

    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        [self.next_check, self.download_retry].into_iter().flatten().min()
    }

    pub(crate) fn tick(&mut self, now: Instant, offline: bool) -> bool {
        let mut changed = false;

        if self.download_retry.is_some_and(|due| due <= now) {
            if offline {
                self.download_retry = Some(now + Self::OFFLINE_RETRY);
            } else {
                changed |= self.install();
            }
        }

        if self.next_check.is_some_and(|due| due <= now) {
            if offline {
                self.next_check = Some(now + Self::OFFLINE_RETRY);
            } else {
                self.next_check = Some(now + Self::CHECK_INTERVAL);
                changed |= self.check(UpdateCheckKind::Automatic);
            }
        }

        changed
    }

    pub(crate) fn check(&mut self, kind: UpdateCheckKind) -> bool {
        if self.checking.is_some() {
            if kind == UpdateCheckKind::Manual {
                self.checking = Some(kind);
            }

            return kind == UpdateCheckKind::Manual;
        }

        if !self.settled() || !self.send(UpdateCommand::Check) {
            return false;
        }

        self.checking = Some(kind);

        true
    }

    pub(crate) fn install(&mut self) -> bool {
        let (UpdateState::Available(offer) | UpdateState::DownloadFailed(offer)) = &self.state else {
            return false;
        };
        let offer = offer.clone();

        if !self.send(UpdateCommand::Download(offer.info.clone())) {
            return false;
        }

        self.download_retry = None;
        self.state = UpdateState::Downloading { offer, received_bytes: 0 };

        true
    }

    pub(crate) fn restart(&mut self) {
        let UpdateState::Ready(offer) = &self.state else {
            return;
        };
        let offer = offer.clone();

        if self.send(UpdateCommand::Apply(Box::new(offer.info.TargetFullRelease.clone()))) {
            self.state = UpdateState::Restarting(offer);
        }
    }

    pub(crate) fn receive(&mut self, reply: UpdateReply) -> bool {
        match reply {
            UpdateReply::Checked(answer) => {
                self.checked(answer);

                true
            }
            UpdateReply::Received(bytes) => match &mut self.state {
                UpdateState::Downloading { received_bytes, .. } => {
                    *received_bytes += bytes;

                    true
                }
                _ => false,
            },
            UpdateReply::Downloaded(result) => {
                let UpdateState::Downloading { offer, .. } = &self.state else {
                    return false;
                };
                let offer = offer.clone();

                self.state = match result {
                    Ok(()) => {
                        self.download_retry_delay = Self::FIRST_DOWNLOAD_RETRY;

                        UpdateState::Ready(offer)
                    }
                    Err(_) => self.download_failed(offer),
                };

                true
            }
            UpdateReply::Applying(result) => {
                let UpdateState::Restarting(offer) = &self.state else {
                    return false;
                };
                let offer = offer.clone();

                match result {
                    Ok(()) => self.applying = true,
                    Err(_) => self.state = self.download_failed(offer),
                }

                true
            }
        }
    }

    fn settled(&self) -> bool {
        matches!(
            self.state,
            UpdateState::Idle
                | UpdateState::Current
                | UpdateState::CheckFailed
                | UpdateState::Available(_)
                | UpdateState::DownloadFailed(_)
        )
    }

    fn checked(&mut self, answer: Result<Option<UpdateOffer>, String>) {
        let kind = self.checking.take();

        match answer {
            Ok(found) => {
                self.checked_at = Some(Instant::now());

                if self.settled() {
                    self.state = found.map_or(UpdateState::Current, UpdateState::Available);
                }
            }
            Err(_) if kind == Some(UpdateCheckKind::Manual) => {
                if matches!(self.state, UpdateState::Idle | UpdateState::Current) {
                    self.state = UpdateState::CheckFailed;
                }
            }
            Err(_) => self.next_check = Some(Instant::now() + Self::FAILED_CHECK_RETRY),
        }
    }

    fn download_failed(&mut self, offer: UpdateOffer) -> UpdateState {
        self.download_retry = Some(Instant::now() + self.download_retry_delay);
        self.download_retry_delay = (self.download_retry_delay * 2).min(Self::CHECK_INTERVAL);

        UpdateState::DownloadFailed(offer)
    }

    fn unsupported(support: UpdateSupport) -> Self {
        Self {
            commands: None,
            support,
            state: UpdateState::Idle,
            checking: None,
            checked_at: None,
            next_check: None,
            download_retry: None,
            download_retry_delay: Self::FIRST_DOWNLOAD_RETRY,
            applying: false,
        }
    }

    fn send(&self, command: UpdateCommand) -> bool {
        self.commands.as_ref().is_some_and(|commands| commands.send(command).is_ok())
    }
}
