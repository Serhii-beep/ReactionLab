use crate::cache_entry::CacheEntry;
use crate::fetch_policy::FetchPolicy;

pub(crate) struct CatalogJob {
    pub(crate) ticket: u64,
    pub(crate) url: String,
    pub(crate) policy: FetchPolicy,
    pub(crate) cache: CacheEntry,
}
