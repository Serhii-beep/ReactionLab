use crate::engine_operation::EngineOperation;

pub(crate) enum EngineCommand {
    Load { elements_json: String, reference_json: String },
    Ask { ticket: u64, operation: EngineOperation, request_json: String },
}
