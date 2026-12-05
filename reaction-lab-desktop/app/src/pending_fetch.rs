use crate::answer_fetch::AnswerFetch;

pub(crate) enum PendingFetch {
    Manifest,
    Elements { document: String },
    Answer(AnswerFetch),
}
