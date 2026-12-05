use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::conditions_entries::ConditionsEntries;
use crate::conditions_request::ConditionsRequest;
use crate::conditions_result::ConditionsResult;
use crate::conditions_verdict::ConditionsVerdict;
use crate::engine::Engine;
use crate::engine_operation::EngineOperation;
use crate::engine_topic::EngineTopic;
use crate::focus_request::FocusRequest;
use crate::focused_conditions::FocusedConditions;
use crate::lab_conditions::LabConditions;
use crate::reaction_conditions::ReactionConditions;
use crate::reaction_energetics_of::ReactionEnergeticsOf;
use crate::reaction_summary::ReactionSummary;
use crate::scored_reaction::ScoredReaction;
use crate::verdict_batch::VerdictBatch;
use crate::verdict_request::VerdictRequest;

pub(crate) struct ConditionsAnalysis {
    batch: Option<VerdictBatch>,
    verdict_key: Option<String>,
    verdict_due: Option<Instant>,
    verdict_waiting: Option<VerdictRequest>,
    verdict_in_flight: Option<(u64, VerdictRequest)>,
    focus_key: Option<String>,
    focus_due: Option<Instant>,
    focus_waiting: Option<Option<FocusRequest>>,
    focus_in_flight: Option<(u64, FocusRequest)>,
    last_generation: u64,
    pub(crate) focused_reaction_id: Option<String>,
    pub(crate) focused: Option<FocusedConditions>,
    pub(crate) focus_failed: bool,
}

impl ConditionsAnalysis {
    const SETTLE_MILLISECONDS: u64 = 40;
    const NO_REACTIONS: &str = "{\"thermalEnergyKilojoulesPerMole\":0,\"reactions\":[]}";

    pub(crate) fn new() -> Self {
        Self {
            batch: None,
            verdict_key: None,
            verdict_due: None,
            verdict_waiting: None,
            verdict_in_flight: None,
            focus_key: None,
            focus_due: None,
            focus_waiting: None,
            focus_in_flight: None,
            last_generation: 0,
            focused_reaction_id: None,
            focused: None,
            focus_failed: false,
        }
    }

    pub(crate) fn verdict_of(&self, reaction_id: &str, lab: LabConditions) -> Option<ConditionsVerdict> {
        self.batch_at(lab).and_then(|batch| batch.verdicts.get(reaction_id).copied())
    }

    pub(crate) fn settled(&self, scored: &[ScoredReaction], lab: LabConditions) -> bool {
        scored.iter().all(|entry| self.verdict_of(&entry.reaction.id, lab).is_some())
    }

    pub(crate) fn runnable_count(&self, scored: &[ScoredReaction], lab: LabConditions) -> usize {
        scored
            .iter()
            .filter(|entry| {
                entry.readiness.runnable
                    && self.verdict_of(&entry.reaction.id, lab).is_some_and(|verdict| !verdict.blocks_run)
            })
            .count()
    }

    pub(crate) fn focused_reaction<'a>(&self, scored: &'a [ScoredReaction]) -> Option<&'a ReactionSummary> {
        scored
            .iter()
            .find(|entry| Some(&entry.reaction.id) == self.focused_reaction_id.as_ref())
            .or_else(|| scored.iter().find(|entry| entry.readiness.runnable))
            .or_else(|| scored.first())
            .map(|entry| &entry.reaction)
    }

    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        [self.verdict_due, self.focus_due].into_iter().flatten().min()
    }

    pub(crate) fn request_verdicts(&mut self, scored: &[ScoredReaction], lab: LabConditions, now: Instant) {
        if scored.is_empty() {
            return;
        }

        let mut ids: Vec<&str> = scored.iter().map(|entry| entry.reaction.id.as_str()).collect();

        ids.sort_unstable();

        let key = format!("{}|{}|{}", lab.kelvin, lab.kilopascals, ids.join(","));

        if self.verdict_key.as_deref() == Some(key.as_str()) {
            return;
        }

        let reactions: Vec<ReactionSummary> = scored.iter().map(|entry| entry.reaction.clone()).collect();
        let described: Vec<(String, _)> = reactions
            .iter()
            .filter_map(|reaction| {
                ConditionsEntries::of(reaction, ConditionsEntries::stoichiometric_moles_of)
                    .map(|entry| (reaction.id.clone(), entry))
            })
            .collect();
        let (described_ids, entries) = described.into_iter().unzip();

        self.verdict_key = Some(key);
        self.verdict_waiting = Some(VerdictRequest { lab, reactions, described_ids, entries });
        self.verdict_due.get_or_insert(now + Duration::from_millis(Self::SETTLE_MILLISECONDS));
    }

    pub(crate) fn request_focus(
        &mut self,
        reaction: Option<&ReactionSummary>,
        counts_by_substance_id: &HashMap<String, u32>,
        lab: LabConditions,
        now: Instant,
    ) {
        let request = reaction.and_then(|reaction| {
            let entry = ConditionsEntries::of(reaction, |participant| {
                f64::from(counts_by_substance_id.get(&participant.substance_id).copied().unwrap_or(0))
            })?;

            Some(FocusRequest { lab, reaction: reaction.clone(), entry })
        });
        let key = request.as_ref().map(|request| {
            let moles: Vec<f64> = request.entry.participants.iter().map(|participant| participant.moles).collect();

            format!("{}|{}|{}|{moles:?}", request.reaction.id, lab.kelvin, lab.kilopascals)
        });

        if key == self.focus_key {
            return;
        }

        self.focus_key = key;
        self.focus_waiting = Some(request);
        self.focus_due.get_or_insert(now + Duration::from_millis(Self::SETTLE_MILLISECONDS));
    }

    pub(crate) fn tick(&mut self, engine: &mut Engine, now: Instant) -> bool {
        let mut changed = false;

        if self.verdict_due.is_some_and(|due| due <= now) {
            self.verdict_due = None;

            if let Some(request) = self.verdict_waiting.take() {
                changed |= self.send_verdicts(engine, request);
            }
        }

        if self.focus_due.is_some_and(|due| due <= now) {
            self.focus_due = None;

            match self.focus_waiting.take() {
                Some(Some(request)) => changed |= self.send_focus(engine, request),
                Some(None) => {
                    self.focus_in_flight = None;
                    changed |= self.focused.take().is_some();
                }
                None => {}
            }
        }

        changed
    }

    pub(crate) fn receive(&mut self, topic: EngineTopic, answer: Result<String, String>) -> bool {
        match topic {
            EngineTopic::Verdicts { generation } => match self.verdict_in_flight.take() {
                Some((sent, request)) if sent == generation => {
                    self.accept_verdicts(&request, answer);

                    true
                }
                other => {
                    self.verdict_in_flight = other;

                    false
                }
            },
            EngineTopic::Focus { generation } => match self.focus_in_flight.take() {
                Some((sent, request)) if sent == generation => {
                    self.accept_focus(request, answer);

                    true
                }
                other => {
                    self.focus_in_flight = other;

                    false
                }
            },
            _ => false,
        }
    }

    fn batch_at(&self, lab: LabConditions) -> Option<&VerdictBatch> {
        self.batch.as_ref().filter(|batch| batch.kelvin == lab.kelvin && batch.kilopascals == lab.kilopascals)
    }

    fn send_verdicts(&mut self, engine: &mut Engine, request: VerdictRequest) -> bool {
        if request.entries.is_empty() {
            self.accept_verdicts(&request, Ok(Self::NO_REACTIONS.to_string()));

            return true;
        }

        let body = ConditionsRequest {
            kelvin: request.lab.kelvin,
            kilopascals: request.lab.kilopascals,
            reactions: request.entries.clone(),
            include_curves: false,
        };
        let generation = self.next_generation();
        let sent = serde_json::to_string(&body).is_ok_and(|json| {
            engine.ask(EngineTopic::Verdicts { generation }, EngineOperation::DescribeConditions, json)
        });

        if sent {
            self.verdict_in_flight = Some((generation, request));

            false
        } else {
            self.accept_verdicts(&request, Err("The chemistry engine is unavailable.".to_string()));

            true
        }
    }

    fn send_focus(&mut self, engine: &mut Engine, request: FocusRequest) -> bool {
        let body = ConditionsRequest {
            kelvin: request.lab.kelvin,
            kilopascals: request.lab.kilopascals,
            reactions: vec![request.entry.clone()],
            include_curves: true,
        };
        let generation = self.next_generation();
        let sent = serde_json::to_string(&body)
            .is_ok_and(|json| engine.ask(EngineTopic::Focus { generation }, EngineOperation::DescribeConditions, json));

        if sent {
            self.focus_in_flight = Some((generation, request));

            false
        } else {
            self.focus_in_flight = None;
            self.focus_failed = true;

            true
        }
    }

    fn next_generation(&mut self) -> u64 {
        self.last_generation += 1;

        self.last_generation
    }

    fn accept_verdicts(&mut self, request: &VerdictRequest, answer: Result<String, String>) {
        let conditions = answer
            .ok()
            .and_then(|body| serde_json::from_str::<ConditionsResult>(&body).ok())
            .map(|result| result.reactions)
            .unwrap_or_default();
        let conditions_by_reaction_id: HashMap<&str, &ReactionConditions> = request
            .described_ids
            .iter()
            .zip(conditions.iter())
            .map(|(reaction_id, conditions)| (reaction_id.as_str(), conditions))
            .collect();
        let none = ReactionConditions::default();
        let verdicts = request
            .reactions
            .iter()
            .map(|reaction| {
                let conditions = conditions_by_reaction_id.get(reaction.id.as_str()).copied().unwrap_or(&none);

                (
                    reaction.id.clone(),
                    ConditionsVerdict::of(
                        conditions,
                        request.lab,
                        ConditionsEntries::in_water(reaction),
                        ReactionEnergeticsOf::reaction(reaction).activation_source,
                    ),
                )
            })
            .collect();

        self.batch = Some(VerdictBatch { kelvin: request.lab.kelvin, kilopascals: request.lab.kilopascals, verdicts });
    }

    fn accept_focus(&mut self, request: FocusRequest, answer: Result<String, String>) {
        match answer.ok().and_then(|body| serde_json::from_str::<ConditionsResult>(&body).ok()) {
            Some(result) => {
                self.focus_failed = false;
                self.focused = Some(FocusedConditions {
                    moles_now: request.entry.participants.iter().map(|participant| participant.moles).collect(),
                    reaction: request.reaction,
                    conditions: result.reactions.into_iter().next().unwrap_or_default(),
                    thermal_energy_kilojoules_per_mole: result.thermal_energy_kilojoules_per_mole,
                    kelvin: request.lab.kelvin,
                    kilopascals: request.lab.kilopascals,
                });
            }
            None => self.focus_failed = true,
        }
    }
}
