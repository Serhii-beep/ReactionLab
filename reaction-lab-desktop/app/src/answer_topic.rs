use crate::listing_kind::ListingKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AnswerTopic {
    Substances { listing: ListingKind, generation: u64 },
    Detail { substance_id: String },
    Reactions { generation: u64 },
    ByStructure { generation: u64 },
    ByFormula { generation: u64 },
}
