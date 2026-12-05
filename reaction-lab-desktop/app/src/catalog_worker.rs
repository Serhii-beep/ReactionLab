use std::hash::{BuildHasher, RandomState};
use std::sync::Mutex;
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use ureq::Agent;
use winit::event_loop::EventLoopProxy;

use crate::app_event::AppEvent;
use crate::catalog_job::CatalogJob;
use crate::catalog_outcome::CatalogOutcome;
use crate::catalog_reply::CatalogReply;
use crate::fetch_attempt::FetchAttempt;
use crate::fetch_policy::FetchPolicy;

pub(crate) struct CatalogWorker {
    agent: Agent,
    proxy: EventLoopProxy<AppEvent>,
}

impl CatalogWorker {
    const RETRIES: i32 = 3;
    const FIRST_RETRY_SECONDS: f64 = 1.0;
    const BUSY_RETRIES: u32 = 2;
    const DEFAULT_RETRY_AFTER_SECONDS: f64 = 1.0;
    const BODY_LIMIT_BYTES: u64 = 64 * 1024 * 1024;
    const RELEASE_HEADER: &str = "Catalog-Release";

    pub(crate) fn new(agent: Agent, proxy: EventLoopProxy<AppEvent>) -> Self {
        Self { agent, proxy }
    }

    pub(crate) fn run(self, jobs: &Mutex<Receiver<CatalogJob>>) {
        loop {
            let job = match jobs.lock() {
                Ok(receiver) => receiver.recv(),
                Err(_) => return,
            };
            let Ok(job) = job else {
                return;
            };
            let outcome = self.fetch(&job);

            if self.proxy.send_event(AppEvent::Catalog(CatalogReply { ticket: job.ticket, outcome })).is_err() {
                return;
            }
        }
    }

    pub(crate) fn jitter() -> f64 {
        let bits = RandomState::new().hash_one(Instant::now());

        (bits >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn fetch(&self, job: &CatalogJob) -> CatalogOutcome {
        let mut retries = 0;
        let mut busy_retries = 0;

        loop {
            match (job.policy, self.attempt(&job.url)) {
                (_, FetchAttempt::Settled(outcome)) => return outcome,
                (FetchPolicy::Resilient, FetchAttempt::Retryable | FetchAttempt::Busy { .. })
                    if retries < Self::RETRIES =>
                {
                    retries += 1;
                    thread::sleep(Duration::from_secs_f64(
                        Self::jitter() * Self::FIRST_RETRY_SECONDS * 3_f64.powi(retries - 1),
                    ));
                }
                (FetchPolicy::ReleaseAnswer, FetchAttempt::Busy { retry_after_seconds })
                    if busy_retries < Self::BUSY_RETRIES =>
                {
                    busy_retries += 1;
                    thread::sleep(Duration::from_secs_f64(retry_after_seconds * (1.0 + Self::jitter())));
                }
                (_, FetchAttempt::Retryable | FetchAttempt::Busy { .. }) => return CatalogOutcome::Unreachable,
            }
        }
    }

    fn attempt(&self, url: &str) -> FetchAttempt {
        let Ok(mut response) = self.agent.get(url).header("Accept", "application/json").call() else {
            return FetchAttempt::Retryable;
        };
        let header = |name: &str| {
            response.headers().get(name).and_then(|value| value.to_str().ok()).map(|value| value.trim().to_string())
        };
        let release = header(Self::RELEASE_HEADER).filter(|release| !release.is_empty());
        let retry_after_seconds = header("Retry-After")
            .and_then(|seconds| seconds.parse::<f64>().ok())
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
            .unwrap_or(Self::DEFAULT_RETRY_AFTER_SECONDS);

        match response.status().as_u16() {
            200..=299 => match response.body_mut().with_config().limit(Self::BODY_LIMIT_BYTES).read_to_string() {
                Ok(body) => FetchAttempt::Settled(CatalogOutcome::Answered { body, release }),
                Err(_) => FetchAttempt::Retryable,
            },
            400 => FetchAttempt::Settled(CatalogOutcome::Rejected),
            404 => FetchAttempt::Settled(CatalogOutcome::NotFound),
            503 => FetchAttempt::Busy { retry_after_seconds },
            408 | 425 | 429 | 500..=599 => FetchAttempt::Retryable,
            _ => FetchAttempt::Settled(CatalogOutcome::Failed),
        }
    }
}
