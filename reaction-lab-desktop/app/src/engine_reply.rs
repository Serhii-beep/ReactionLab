#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EngineReply {
    Loaded(Result<(), String>),
    Answered { ticket: u64, answer: Result<String, String> },
}
