use std::collections::BTreeMap;

use crate::engine::Engine;
use crate::engine_operation::EngineOperation;
use crate::engine_topic::EngineTopic;
use crate::predicted_reaction::PredictedReaction;
use crate::prediction_request::PredictionRequest;
use crate::prediction_result::PredictionResult;
use crate::standard_state::StandardState;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct BenchPrediction {
    pub(crate) predicted: Vec<PredictedReaction>,
    pub(crate) loading: bool,
    pub(crate) failed: bool,
    shown_formulas: Option<Vec<String>>,
    last_generation: u64,
}

impl BenchPrediction {
    pub(crate) fn new() -> Self {
        Self { predicted: Vec::new(), loading: false, failed: false, shown_formulas: None, last_generation: 0 }
    }

    pub(crate) fn follow(&mut self, open: bool, entries: &[WorkspaceItem], engine: &mut Engine) {
        let formulas = open.then(|| {
            let mut formulas: Vec<String> = entries.iter().map(|entry| entry.substance.formula.clone()).collect();

            formulas.sort();
            formulas.dedup();

            formulas
        });

        if formulas == self.shown_formulas {
            return;
        }

        self.shown_formulas = formulas.clone();

        let Some(formulas) = formulas else {
            return;
        };

        if formulas.is_empty() {
            self.predicted.clear();

            return;
        }

        let standard_states: BTreeMap<String, StandardState> = entries
            .iter()
            .filter_map(|entry| {
                let state = entry.substance.state_at_room_temperature.and_then(StandardState::of)?;

                Some((entry.substance.formula.clone(), state))
            })
            .collect();
        let Ok(json) = serde_json::to_string(&PredictionRequest { formulas, standard_states }) else {
            return;
        };

        self.last_generation += 1;
        self.loading = true;
        self.failed = false;

        if !engine.ask(EngineTopic::Prediction { generation: self.last_generation }, EngineOperation::Predict, json) {
            self.loading = false;
            self.failed = true;
        }
    }

    pub(crate) fn receive(&mut self, generation: u64, answer: Result<String, String>) {
        if generation != self.last_generation {
            return;
        }

        self.loading = false;

        match answer.ok().and_then(|body| serde_json::from_str::<PredictionResult>(&body).ok()) {
            Some(result) => {
                self.failed = result.error.is_some();
                self.predicted = result.reactions.unwrap_or_default();
            }
            None => self.failed = true,
        }
    }
}
