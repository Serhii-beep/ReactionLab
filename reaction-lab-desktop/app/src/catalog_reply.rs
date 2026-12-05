use crate::catalog_outcome::CatalogOutcome;

pub(crate) struct CatalogReply {
    pub(crate) ticket: u64,
    pub(crate) outcome: CatalogOutcome,
    pub(crate) from_cache: bool,
}
