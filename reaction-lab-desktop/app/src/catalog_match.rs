use std::time::{Duration, Instant};

use crate::answer_failure::AnswerFailure;
use crate::answer_topic::AnswerTopic;
use crate::catalog::Catalog;
use crate::constitution::Constitution;
use crate::cursor_page::CursorPage;
use crate::engine::Engine;
use crate::engine_operation::EngineOperation;
use crate::engine_topic::EngineTopic;
use crate::form_encoding::FormEncoding;
use crate::match_query::MatchQuery;
use crate::search_key::SearchKey;
use crate::sketch_request::SketchRequest;
use crate::structure_key_result::StructureKeyResult;
use crate::substance_detail::SubstanceDetail;
use crate::substance_summary::SubstanceSummary;

pub(crate) struct CatalogMatch {
    pub(crate) found: Option<SubstanceDetail>,
    pub(crate) matching: bool,
    query: Option<MatchQuery>,
    due: Option<Instant>,
    generation: u64,
    candidates: Vec<String>,
}

impl CatalogMatch {
    const QUIET_MILLISECONDS: u64 = 400;
    const CANDIDATE_LIMIT: usize = 10;
    const LARGEST_FORMULA_DECIDED: usize = 2;

    pub(crate) fn new() -> Self {
        Self { found: None, matching: false, query: None, due: None, generation: 0, candidates: Vec::new() }
    }

    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        self.due
    }

    pub(crate) fn follow(&mut self, query: Option<MatchQuery>, now: Instant) {
        if query == self.query {
            return;
        }

        self.generation += 1;
        self.found = None;
        self.matching = query.is_some();
        self.due = query.as_ref().map(|_| now + Duration::from_millis(Self::QUIET_MILLISECONDS));
        self.candidates.clear();
        self.query = query;
    }

    pub(crate) fn tick(&mut self, engine: &mut Engine, now: Instant) {
        if !self.due.is_some_and(|due| due <= now) {
            return;
        }

        self.due = None;

        let Some(query) = &self.query else {
            return;
        };
        let sent = serde_json::to_string(&SketchRequest::of(&query.sketch)).is_ok_and(|json| {
            engine.ask(EngineTopic::SketchKey { generation: self.generation }, EngineOperation::StructureKey, json)
        });

        if !sent {
            self.finish(None);
        }
    }

    pub(crate) fn receive_key(&mut self, generation: u64, answer: Result<String, String>, catalog: &mut Catalog) {
        if generation != self.generation || !self.matching {
            return;
        }

        match answer.ok().and_then(|body| serde_json::from_str::<StructureKeyResult>(&body).ok()) {
            Some(result) => {
                catalog.ask(AnswerTopic::ByStructure { generation }, format!("substances/by-structure/{}", result.key))
            }
            None => self.finish(None),
        }
    }

    pub(crate) fn receive_by_structure(
        &mut self,
        generation: u64,
        body: Result<String, AnswerFailure>,
        catalog: &mut Catalog,
    ) {
        if generation != self.generation || !self.matching {
            return;
        }

        let Some(query) = self.query.clone() else {
            return;
        };
        let Some(candidates) = body.ok().and_then(|body| serde_json::from_str::<Vec<SubstanceDetail>>(&body).ok())
        else {
            self.finish(None);

            return;
        };

        if let Some(found) = candidates.into_iter().find(|candidate| Self::matches(candidate, &query)) {
            catalog.remember_detail(found.clone());
            self.finish(Some(found));
        } else if query.sketch.atoms.len() > Self::LARGEST_FORMULA_DECIDED {
            self.finish(None);
        } else {
            match SearchKey::term_of(&query.hill) {
                Some(term) => catalog.ask(
                    AnswerTopic::ByFormula { generation },
                    format!("substances{}", FormEncoding::query(&[("q", term.as_str())])),
                ),
                None => self.finish(None),
            }
        }
    }

    pub(crate) fn receive_by_formula(
        &mut self,
        generation: u64,
        body: Result<String, AnswerFailure>,
        catalog: &mut Catalog,
    ) {
        if generation != self.generation || !self.matching {
            return;
        }

        let Some(page) = body.ok().and_then(|body| serde_json::from_str::<CursorPage<SubstanceSummary>>(&body).ok())
        else {
            self.finish(None);

            return;
        };

        self.candidates = page.items.iter().take(Self::CANDIDATE_LIMIT).map(|candidate| candidate.id.clone()).collect();

        for candidate in &self.candidates {
            catalog.ensure_detail(candidate);
        }

        self.settle(catalog);
    }

    pub(crate) fn settle(&mut self, catalog: &Catalog) {
        if self.candidates.is_empty() || !self.matching {
            return;
        }

        if self.candidates.iter().any(|candidate| catalog.detail_failed(candidate)) {
            self.finish(None);

            return;
        }

        let Some(details) =
            self.candidates.iter().map(|candidate| catalog.detail(candidate).cloned()).collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let Some(query) = self.query.clone() else {
            return;
        };

        self.finish(details.into_iter().find(|detail| Self::matches(detail, &query)));
    }

    fn finish(&mut self, found: Option<SubstanceDetail>) {
        self.found = found;
        self.matching = false;
        self.candidates.clear();
    }

    fn matches(detail: &SubstanceDetail, query: &MatchQuery) -> bool {
        if detail.hill_formula != query.hill {
            return false;
        }

        let Some(structure) = &detail.structure else {
            return query.sketch.atoms.len() <= Self::LARGEST_FORMULA_DECIDED;
        };

        Constitution {
            symbols: structure.atoms.iter().map(|atom| atom.symbol.clone()).collect(),
            bonds: structure.bonds.iter().map(|bond| (bond.from_atom_index, bond.to_atom_index)).collect(),
        }
        .same_as(&Constitution {
            symbols: query.sketch.atoms.iter().map(|atom| atom.symbol.clone()).collect(),
            bonds: query.sketch.bonds.iter().map(|bond| (bond.from, bond.to)).collect(),
        })
    }
}
