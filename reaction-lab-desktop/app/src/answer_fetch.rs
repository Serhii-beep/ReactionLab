use crate::answer_topic::AnswerTopic;

#[derive(Clone, Debug)]
pub(crate) struct AnswerFetch {
    pub(crate) topic: AnswerTopic,
    pub(crate) path: String,
    pub(crate) release: Option<String>,
    pub(crate) after_not_found: bool,
}
