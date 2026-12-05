use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use winit::event_loop::EventLoopProxy;

use crate::answer_failure::AnswerFailure;
use crate::answer_fetch::AnswerFetch;
use crate::answer_topic::AnswerTopic;
use crate::app_event::AppEvent;
use crate::catalog_client::CatalogClient;
use crate::catalog_event::CatalogEvent;
use crate::catalog_manifest::CatalogManifest;
use crate::catalog_outcome::CatalogOutcome;
use crate::catalog_reply::CatalogReply;
use crate::catalog_worker::CatalogWorker;
use crate::element_summary::ElementSummary;
use crate::language::Language;
use crate::pending_fetch::PendingFetch;
use crate::substance_detail::SubstanceDetail;
use crate::user_molecules::UserMolecules;

pub(crate) struct Catalog {
    client: CatalogClient,
    language: Language,
    manifest: Option<CatalogManifest>,
    moved_to: Option<String>,
    failed: bool,
    offline: bool,
    manifest_ticket: Option<u64>,
    recovery_at: Option<Instant>,
    pending: HashMap<u64, PendingFetch>,
    awaiting_manifest: Vec<AnswerFetch>,
    elements: Vec<ElementSummary>,
    elements_document: Option<String>,
    reference: Option<String>,
    reference_document: Option<String>,
    details: HashMap<String, SubstanceDetail>,
    detail_failures: HashSet<String>,
    detail_pending: HashSet<String>,
    events: Vec<CatalogEvent>,
}

impl Catalog {
    const FALLBACK_LANGUAGE: Language = Language::English;
    const RECOVERY_SECONDS: f64 = 30.0;

    pub(crate) fn start(proxy: &EventLoopProxy<AppEvent>, language: Language) -> Self {
        let mut catalog = Self {
            client: CatalogClient::start(proxy),
            language,
            manifest: None,
            moved_to: None,
            failed: false,
            offline: false,
            manifest_ticket: None,
            recovery_at: None,
            pending: HashMap::new(),
            awaiting_manifest: Vec::new(),
            elements: Vec::new(),
            elements_document: None,
            reference: None,
            reference_document: None,
            details: HashMap::new(),
            detail_failures: HashSet::new(),
            detail_pending: HashSet::new(),
            events: Vec::new(),
        };

        if let Some(manifest) = catalog.client.cached_manifest() {
            catalog.adopt(manifest);
        }

        catalog.load_manifest();

        catalog
    }

    pub(crate) fn release(&self) -> Option<&str> {
        let known = self.manifest.as_ref().map(|manifest| manifest.release.as_str())?;

        match self.moved_to.as_deref() {
            Some(moved) if moved > known => Some(moved),
            _ => Some(known),
        }
    }

    pub(crate) fn is_loading(&self) -> bool {
        self.manifest.is_none() && !self.failed
    }

    pub(crate) fn failed(&self) -> bool {
        self.manifest.is_none() && self.failed
    }

    pub(crate) fn offline(&self) -> bool {
        self.offline
    }

    pub(crate) fn elements(&self) -> &[ElementSummary] {
        &self.elements
    }

    pub(crate) fn reference(&self) -> Option<&str> {
        self.reference.as_deref()
    }

    pub(crate) fn element(&self, symbol: &str) -> Option<&ElementSummary> {
        self.elements.iter().find(|element| element.symbol == symbol)
    }

    pub(crate) fn detail(&self, substance_id: &str) -> Option<&SubstanceDetail> {
        self.details.get(substance_id)
    }

    pub(crate) fn details(&self) -> &HashMap<String, SubstanceDetail> {
        &self.details
    }

    pub(crate) fn detail_failed(&self, substance_id: &str) -> bool {
        self.detail_failures.contains(substance_id)
    }

    pub(crate) fn take_events(&mut self) -> Vec<CatalogEvent> {
        std::mem::take(&mut self.events)
    }

    pub(crate) fn set_language(&mut self, language: Language) {
        if language != self.language {
            self.language = language;
            self.load_elements();
        }
    }

    pub(crate) fn ask(&mut self, topic: AnswerTopic, path: String) {
        self.send_answer(AnswerFetch { topic, path, release: None, after_not_found: false });
    }

    pub(crate) fn remember_detail(&mut self, detail: SubstanceDetail) {
        self.detail_failures.remove(&detail.id);
        self.details.insert(detail.id.clone(), detail);
        self.events.push(CatalogEvent::DetailsChanged);
    }

    pub(crate) fn ensure_detail(&mut self, substance_id: &str) {
        if UserMolecules::is_user_molecule_id(substance_id)
            || self.details.contains_key(substance_id)
            || self.detail_failures.contains(substance_id)
            || self.detail_pending.contains(substance_id)
        {
            return;
        }

        self.detail_pending.insert(substance_id.to_string());
        self.ask(AnswerTopic::Detail { substance_id: substance_id.to_string() }, format!("substances/{substance_id}"));
    }

    pub(crate) fn retry_detail(&mut self, substance_id: &str) {
        self.detail_failures.remove(substance_id);
        self.ensure_detail(substance_id);
    }

    pub(crate) fn reload(&mut self) {
        if (self.failed() || self.offline) && self.manifest_ticket.is_none() {
            self.load_manifest();
        }
    }

    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        self.recovery_at.filter(|_| self.failed() || self.offline)
    }

    pub(crate) fn tick(&mut self, now: Instant) {
        if self.recovery_at.is_some_and(|due| due <= now) {
            self.recovery_at = None;
            self.reload();
        }
    }

    pub(crate) fn receive(&mut self, reply: CatalogReply) {
        let reconnected = !reply.from_cache && self.note_contact(&reply.outcome);
        let fetch = self.pending.remove(&reply.ticket);
        let manifest_answered = matches!(fetch, Some(PendingFetch::Manifest));

        match fetch {
            Some(PendingFetch::Manifest) => self.receive_manifest(reply.outcome),
            Some(PendingFetch::Elements { document }) => self.receive_elements(&document, reply.outcome),
            Some(PendingFetch::Reference { document }) => self.receive_reference(&document, reply.outcome),
            Some(PendingFetch::Answer(fetch)) => self.receive_answer(fetch, reply.outcome),
            None => {}
        }

        if reconnected {
            if !manifest_answered {
                self.load_manifest();
            }

            self.reconnected();
        }
    }

    fn note_contact(&mut self, outcome: &CatalogOutcome) -> bool {
        let offline = matches!(outcome, CatalogOutcome::Unreachable);

        if offline == self.offline {
            return false;
        }

        self.offline = offline;
        self.events.push(CatalogEvent::ConnectivityChanged);

        if offline {
            if self.recovery_at.is_none() {
                self.schedule_recovery();
            }

            return false;
        }

        if !self.failed() {
            self.recovery_at = None;
        }

        true
    }

    fn reconnected(&mut self) {
        for substance_id in std::mem::take(&mut self.detail_failures) {
            self.ensure_detail(&substance_id);
        }

        self.load_elements();
        self.load_reference();
    }

    fn schedule_recovery(&mut self) {
        self.recovery_at =
            Some(Instant::now() + Duration::from_secs_f64(Self::RECOVERY_SECONDS * (0.5 + CatalogWorker::jitter())));
    }

    fn load_manifest(&mut self) {
        if self.manifest_ticket.is_some() {
            return;
        }

        let ticket = self.client.manifest();

        self.manifest_ticket = Some(ticket);
        self.pending.insert(ticket, PendingFetch::Manifest);
    }

    fn receive_manifest(&mut self, outcome: CatalogOutcome) {
        self.manifest_ticket = None;

        let manifest = match outcome {
            CatalogOutcome::Answered { body, .. } => serde_json::from_str::<CatalogManifest>(&body).ok(),
            _ => None,
        };

        match manifest {
            Some(manifest) => self.adopt(manifest),
            None if self.manifest.is_none() => {
                if !self.failed {
                    self.failed = true;
                    self.events.push(CatalogEvent::AvailabilityChanged);
                }

                self.schedule_recovery();

                for fetch in std::mem::take(&mut self.awaiting_manifest) {
                    self.fail_answer(fetch.topic, AnswerFailure::Unavailable);
                }
            }
            None => {
                if self.offline {
                    self.schedule_recovery();
                }

                self.flush_awaiting();
            }
        }
    }

    fn adopt(&mut self, manifest: CatalogManifest) {
        let before = self.release().map(str::to_string);
        let recovered = self.manifest.is_none() && self.failed;
        let newer = self.manifest.as_ref().is_none_or(|current| manifest.release > current.release);

        if newer {
            self.manifest = Some(manifest);
        }

        self.failed = false;
        self.recovery_at = None;

        if recovered {
            self.events.push(CatalogEvent::AvailabilityChanged);

            for substance_id in std::mem::take(&mut self.detail_failures) {
                self.ensure_detail(&substance_id);
            }
        }

        if before.is_some() && before.as_deref() != self.release() {
            self.release_moved();
        }

        self.load_elements();
        self.load_reference();
        self.flush_awaiting();
    }

    fn flush_awaiting(&mut self) {
        let current = self.release().map(str::to_string);

        for fetch in std::mem::take(&mut self.awaiting_manifest) {
            match (&current, fetch.after_not_found) {
                (Some(release), true) if fetch.release.as_deref() == Some(release.as_str()) => {
                    self.fail_answer(fetch.topic, AnswerFailure::NotFound);
                }
                (Some(_), _) => self.send_answer(fetch),
                (None, _) => self.fail_answer(fetch.topic, AnswerFailure::Unavailable),
            }
        }
    }

    fn load_elements(&mut self) {
        let Some(documents) = self.manifest.as_ref().map(|manifest| &manifest.documents.elements) else {
            return;
        };
        let Some(document) =
            documents.get(self.language.code()).or_else(|| documents.get(Self::FALLBACK_LANGUAGE.code())).cloned()
        else {
            return;
        };
        let already = self.elements_document.as_deref() == Some(document.as_str())
            || self
                .pending
                .values()
                .any(|fetch| matches!(fetch, PendingFetch::Elements { document: loading } if *loading == document));

        if !already {
            let ticket = self.client.document(&document);

            self.pending.insert(ticket, PendingFetch::Elements { document });
        }
    }

    fn receive_elements(&mut self, document: &str, outcome: CatalogOutcome) {
        let wanted = self.manifest.as_ref().and_then(|manifest| {
            let documents = &manifest.documents.elements;

            documents.get(self.language.code()).or_else(|| documents.get(Self::FALLBACK_LANGUAGE.code()))
        });

        if wanted.map(String::as_str) != Some(document) {
            return;
        }

        if let CatalogOutcome::Answered { body, .. } = outcome
            && let Ok(elements) = serde_json::from_str::<Vec<ElementSummary>>(&body)
        {
            self.elements = elements;
            self.elements_document = Some(document.to_string());
            self.events.push(CatalogEvent::ElementsChanged);
        }
    }

    fn load_reference(&mut self) {
        let Some(document) = self.manifest.as_ref().map(|manifest| manifest.documents.reference.clone()) else {
            return;
        };
        let already = self.reference_document.as_deref() == Some(document.as_str())
            || self
                .pending
                .values()
                .any(|fetch| matches!(fetch, PendingFetch::Reference { document: loading } if *loading == document));

        if !already {
            let ticket = self.client.document(&document);

            self.pending.insert(ticket, PendingFetch::Reference { document });
        }
    }

    fn receive_reference(&mut self, document: &str, outcome: CatalogOutcome) {
        let wanted = self.manifest.as_ref().map(|manifest| manifest.documents.reference.as_str());

        if let CatalogOutcome::Answered { body, .. } = outcome
            && wanted == Some(document)
            && serde_json::from_str::<serde::de::IgnoredAny>(&body).is_ok()
        {
            self.reference = Some(body);
            self.reference_document = Some(document.to_string());
            self.events.push(CatalogEvent::ReferenceChanged);
        }
    }

    fn release_moved(&mut self) {
        self.events.push(CatalogEvent::ReleaseChanged);

        let substance_ids: Vec<String> =
            self.details.keys().filter(|substance_id| !self.detail_pending.contains(*substance_id)).cloned().collect();

        for substance_id in substance_ids {
            self.detail_pending.insert(substance_id.clone());
            self.ask(AnswerTopic::Detail { substance_id: substance_id.clone() }, format!("substances/{substance_id}"));
        }
    }

    fn send_answer(&mut self, mut fetch: AnswerFetch) {
        let Some(release) = self.release().map(str::to_string) else {
            if self.failed() {
                self.fail_answer(fetch.topic, AnswerFailure::Unavailable);
            } else {
                self.awaiting_manifest.push(fetch);
            }

            return;
        };
        let ticket = self.client.answer(&release, self.language, &fetch.path);

        fetch.release = Some(release);
        self.pending.insert(ticket, PendingFetch::Answer(fetch));
    }

    fn receive_answer(&mut self, fetch: AnswerFetch, outcome: CatalogOutcome) {
        match outcome {
            CatalogOutcome::Answered { body, release } => {
                if let (Some(named), Some(current)) = (release, self.release())
                    && named.as_str() > current
                {
                    self.moved_to = Some(named);
                    self.release_moved();
                    self.load_manifest();
                }

                self.answer(fetch.topic, body);
            }
            CatalogOutcome::NotFound if !fetch.after_not_found => {
                self.awaiting_manifest.push(AnswerFetch { after_not_found: true, ..fetch });
                self.load_manifest();
            }
            CatalogOutcome::NotFound => self.fail_answer(fetch.topic, AnswerFailure::NotFound),
            CatalogOutcome::Rejected => self.fail_answer(fetch.topic, AnswerFailure::Rejected),
            CatalogOutcome::Unreachable | CatalogOutcome::Unavailable => {
                self.fail_answer(fetch.topic, AnswerFailure::Unavailable);
            }
            CatalogOutcome::Failed => self.fail_answer(fetch.topic, AnswerFailure::Failed),
        }
    }

    fn answer(&mut self, topic: AnswerTopic, body: String) {
        if let AnswerTopic::Detail { substance_id } = &topic {
            self.detail_pending.remove(substance_id);

            match serde_json::from_str::<SubstanceDetail>(&body) {
                Ok(detail) => {
                    self.details.insert(substance_id.clone(), detail);
                }
                Err(_) if !self.details.contains_key(substance_id) => {
                    self.detail_failures.insert(substance_id.clone());
                }
                Err(_) => {}
            }

            self.events.push(CatalogEvent::DetailsChanged);

            return;
        }

        self.events.push(CatalogEvent::Answered { topic, body });
    }

    fn fail_answer(&mut self, topic: AnswerTopic, failure: AnswerFailure) {
        if let AnswerTopic::Detail { substance_id } = &topic {
            self.detail_pending.remove(substance_id);

            if !self.details.contains_key(substance_id) {
                self.detail_failures.insert(substance_id.clone());
            }

            self.events.push(CatalogEvent::DetailsChanged);

            return;
        }

        self.events.push(CatalogEvent::Unanswered { topic, failure });
    }
}
