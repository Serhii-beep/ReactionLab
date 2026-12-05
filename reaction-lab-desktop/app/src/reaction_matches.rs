use std::collections::HashMap;

use crate::answer_failure::AnswerFailure;
use crate::answer_topic::AnswerTopic;
use crate::catalog::Catalog;
use crate::cursor_page::CursorPage;
use crate::reaction_summary::ReactionSummary;
use crate::readiness::Readiness;
use crate::scored_reaction::ScoredReaction;

pub(crate) struct ReactionMatches {
    request: Option<String>,
    reactions: Vec<ReactionSummary>,
    loading: bool,
    failure: Option<AnswerFailure>,
    generation: u64,
}

impl ReactionMatches {
    const MAXIMUM_BENCH_SUBSTANCES: usize = 32;

    pub(crate) fn new() -> Self {
        Self { request: None, reactions: Vec::new(), loading: false, failure: None, generation: 0 }
    }

    pub(crate) fn is_loading(&self) -> bool {
        self.loading
    }

    pub(crate) fn failure(&self) -> Option<AnswerFailure> {
        self.failure
    }

    pub(crate) fn scored(&self, counts_by_substance_id: &HashMap<String, u32>) -> Vec<ScoredReaction> {
        let mut scored: Vec<ScoredReaction> = self
            .reactions
            .iter()
            .map(|reaction| ScoredReaction {
                reaction: reaction.clone(),
                readiness: Readiness::of(reaction, counts_by_substance_id),
            })
            .collect();

        scored.sort_by_key(|entry| !entry.readiness.runnable);

        scored
    }

    pub(crate) fn match_bench(&mut self, catalog: &mut Catalog, substance_ids: &[String], forced: bool) {
        let mut unique: Vec<&String> = Vec::new();

        for id in substance_ids {
            if !unique.contains(&id) {
                unique.push(id);
            }
        }

        let mut bench: Vec<&String> = unique.split_off(unique.len().saturating_sub(Self::MAXIMUM_BENCH_SUBSTANCES));

        bench.sort();

        let request = (!bench.is_empty()).then(|| {
            format!(
                "reactions?available={}&match=Partial",
                bench.iter().map(|id| id.as_str()).collect::<Vec<_>>().join(",")
            )
        });
        let request = request.map(|path| format!("{}|{path}", catalog.release().unwrap_or_default()));

        if request == self.request && !forced {
            return;
        }

        self.request = request;
        self.generation += 1;

        match &self.request {
            Some(keyed) => {
                let path = keyed.split_once('|').map_or(keyed.as_str(), |(_, path)| path).to_string();

                self.loading = true;
                catalog.ask(AnswerTopic::Reactions { generation: self.generation }, path);
            }
            None => {
                self.loading = false;
                self.failure = None;
                self.reactions.clear();
            }
        }
    }

    pub(crate) fn receive(&mut self, generation: u64, answer: Result<CursorPage<ReactionSummary>, AnswerFailure>) {
        if generation != self.generation {
            return;
        }

        self.loading = false;

        match answer {
            Ok(page) => {
                self.failure = None;
                self.reactions = page.items;
            }
            Err(failure) => {
                self.failure = Some(failure);
                self.reactions.clear();
            }
        }
    }
}
