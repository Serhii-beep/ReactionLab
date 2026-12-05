use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use winit::event_loop::EventLoopProxy;

use crate::app_event::AppEvent;
use crate::cache_entry::CacheEntry;
use crate::catalog_cache::CatalogCache;
use crate::catalog_job::CatalogJob;
use crate::catalog_manifest::CatalogManifest;
use crate::catalog_worker::CatalogWorker;
use crate::fetch_policy::FetchPolicy;
use crate::language::Language;

pub(crate) struct CatalogClient {
    base_url: String,
    cache: CatalogCache,
    jobs: Sender<CatalogJob>,
    last_ticket: u64,
}

impl CatalogClient {
    const WORKERS: usize = 4;
    const TIMEOUT_SECONDS: u64 = 30;
    const BASE_URL_VARIABLE: &str = "REACTIONLAB_CATALOG_URL";
    const DEFAULT_BASE_URL: &str = "https://localhost:5001/catalog/v1";

    pub(crate) fn start(proxy: &EventLoopProxy<AppEvent>) -> Self {
        let base_url = std::env::var(Self::BASE_URL_VARIABLE)
            .ok()
            .filter(|url| !url.trim().is_empty())
            .unwrap_or_else(|| Self::DEFAULT_BASE_URL.to_string())
            .trim()
            .trim_end_matches('/')
            .to_string();
        let cache = CatalogCache::open(&base_url);
        let agent = Self::agent();
        let (jobs, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));

        for index in 0..Self::WORKERS {
            let worker = CatalogWorker::new(agent.clone(), cache.clone(), proxy.clone());
            let receiver = Arc::clone(&receiver);
            let spawned = thread::Builder::new().name(format!("catalog-{index}")).spawn(move || worker.run(&receiver));

            drop(spawned);
        }

        Self { base_url, cache, jobs, last_ticket: 0 }
    }

    pub(crate) fn cached_manifest(&self) -> Option<CatalogManifest> {
        self.cache.read(&CacheEntry::Manifest).and_then(|body| serde_json::from_str(&body).ok())
    }

    pub(crate) fn manifest(&mut self) -> u64 {
        self.send(format!("{}/current.json", self.base_url), FetchPolicy::Resilient, CacheEntry::Manifest)
    }

    pub(crate) fn document(&mut self, name: &str) -> u64 {
        self.send(
            format!("{}/{name}", self.base_url),
            FetchPolicy::Resilient,
            CacheEntry::Document { name: name.to_string() },
        )
    }

    pub(crate) fn answer(&mut self, release: &str, language: Language, path: &str) -> u64 {
        let release_path = format!("{}/{path}", language.code());

        self.send(
            format!("{}/releases/{release}/{release_path}", self.base_url),
            FetchPolicy::ReleaseAnswer,
            CacheEntry::Answer { release: release.to_string(), path: release_path },
        )
    }

    fn send(&mut self, url: String, policy: FetchPolicy, cache: CacheEntry) -> u64 {
        self.last_ticket += 1;

        let sent = self.jobs.send(CatalogJob { ticket: self.last_ticket, url, policy, cache });

        drop(sent);

        self.last_ticket
    }

    fn agent() -> Agent {
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();

        Agent::config_builder()
            .tls_config(tls)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(Self::TIMEOUT_SECONDS)))
            .build()
            .new_agent()
    }
}
