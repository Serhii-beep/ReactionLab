use std::sync::mpsc::Receiver;

use reaction_lab_chemistry::ChemistryEngine;
use winit::event_loop::EventLoopProxy;

use crate::app_event::AppEvent;
use crate::engine_command::EngineCommand;
use crate::engine_library::EngineLibrary;
use crate::engine_operation::EngineOperation;
use crate::engine_reply::EngineReply;

pub(crate) struct EngineWorker {
    proxy: EventLoopProxy<AppEvent>,
    engine: Option<ChemistryEngine>,
}

impl EngineWorker {
    pub(crate) fn new(proxy: EventLoopProxy<AppEvent>) -> Self {
        Self { proxy, engine: None }
    }

    pub(crate) fn run(mut self, commands: &Receiver<EngineCommand>) {
        while let Ok(command) = commands.recv() {
            let reply = match command {
                EngineCommand::Load { elements_json, reference_json } => {
                    EngineReply::Loaded(self.load(&elements_json, &reference_json))
                }
                EngineCommand::Ask { ticket, operation, request_json } => {
                    EngineReply::Answered { ticket, answer: self.answer(operation, &request_json) }
                }
            };

            if self.proxy.send_event(AppEvent::Engine(reply)).is_err() {
                return;
            }
        }
    }

    fn load(&mut self, elements_json: &str, reference_json: &str) -> Result<(), String> {
        let library = EngineLibrary::path().ok_or_else(|| "The chemistry engine's library has no path.".to_string())?;
        let engine =
            ChemistryEngine::load(&library, elements_json, reference_json).map_err(|error| error.to_string())?;

        self.engine = Some(engine);

        Ok(())
    }

    fn answer(&self, operation: EngineOperation, request_json: &str) -> Result<String, String> {
        let engine = self.engine.as_ref().ok_or_else(|| "The chemistry engine is not loaded.".to_string())?;
        let answer = match operation {
            EngineOperation::Predict => engine.predict(request_json),
            EngineOperation::DescribeConditions => engine.describe_conditions(request_json),
            EngineOperation::DescribeSketch => engine.describe_sketch(request_json),
            EngineOperation::StructureKey => engine.structure_key(request_json),
        };

        answer.map_err(|error| error.to_string())
    }
}
