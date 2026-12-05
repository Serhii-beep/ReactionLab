use crate::answer_failure::AnswerFailure;
use crate::answer_topic::AnswerTopic;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CatalogEvent {
    ReleaseChanged,
    AvailabilityChanged,
    ConnectivityChanged,
    ElementsChanged,
    ReferenceChanged,
    DetailsChanged,
    Answered { topic: AnswerTopic, body: String },
    Unanswered { topic: AnswerTopic, failure: AnswerFailure },
}
