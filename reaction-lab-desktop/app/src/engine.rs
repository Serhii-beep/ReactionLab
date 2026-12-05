use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::thread;

use winit::event_loop::EventLoopProxy;

use crate::app_event::AppEvent;
use crate::element_entry::ElementEntry;
use crate::element_summary::ElementSummary;
use crate::engine_command::EngineCommand;
use crate::engine_operation::EngineOperation;
use crate::engine_reply::EngineReply;
use crate::engine_state::EngineState;
use crate::engine_topic::EngineTopic;
use crate::engine_worker::EngineWorker;

pub(crate) struct Engine {
    commands: Option<Sender<EngineCommand>>,
    state: EngineState,
    pending: HashMap<u64, EngineTopic>,
    queued: Vec<(u64, EngineOperation, String)>,
    last_ticket: u64,
}

impl Engine {
    pub(crate) fn start(proxy: &EventLoopProxy<AppEvent>) -> Self {
        let (commands, receiver) = mpsc::channel();
        let worker = EngineWorker::new(proxy.clone());
        let spawned = thread::Builder::new().name("chemistry".into()).spawn(move || worker.run(&receiver));

        Self {
            commands: spawned.is_ok().then_some(commands),
            state: EngineState::Waiting,
            pending: HashMap::new(),
            queued: Vec::new(),
            last_ticket: 0,
        }
    }

    pub(crate) fn load(&mut self, elements: &[ElementSummary], reference_json: &str) {
        if self.state != EngineState::Waiting || elements.is_empty() {
            return;
        }

        let entries: Vec<ElementEntry> = elements
            .iter()
            .map(|element| ElementEntry { symbol: element.symbol.clone(), mass: element.mass, period: element.period })
            .collect();
        let Ok(elements_json) = serde_json::to_string(&entries) else {
            return;
        };

        self.state = EngineState::Loading;
        self.send(EngineCommand::Load { elements_json, reference_json: reference_json.to_string() });
    }

    pub(crate) fn ask(&mut self, topic: EngineTopic, operation: EngineOperation, request_json: String) -> bool {
        if let EngineState::Unavailable(_) = self.state {
            return false;
        }

        self.last_ticket += 1;
        self.pending.insert(self.last_ticket, topic);

        if self.state == EngineState::Ready {
            self.send(EngineCommand::Ask { ticket: self.last_ticket, operation, request_json });
        } else {
            self.queued.push((self.last_ticket, operation, request_json));
        }

        true
    }

    pub(crate) fn receive(&mut self, reply: EngineReply) -> Vec<(EngineTopic, Result<String, String>)> {
        match reply {
            EngineReply::Loaded(Ok(())) => {
                self.state = EngineState::Ready;

                for (ticket, operation, request_json) in std::mem::take(&mut self.queued) {
                    self.send(EngineCommand::Ask { ticket, operation, request_json });
                }

                Vec::new()
            }
            EngineReply::Loaded(Err(reason)) => {
                self.state = EngineState::Unavailable(reason.clone());
                self.queued.clear();

                std::mem::take(&mut self.pending).into_values().map(|topic| (topic, Err(reason.clone()))).collect()
            }
            EngineReply::Answered { ticket, answer } => {
                self.pending.remove(&ticket).map(|topic| (topic, answer)).into_iter().collect()
            }
        }
    }

    fn send(&mut self, command: EngineCommand) {
        let sent = self.commands.as_ref().is_some_and(|commands| commands.send(command).is_ok());

        if !sent {
            self.state = EngineState::Unavailable("The chemistry engine's thread is not running.".to_string());
        }
    }
}
