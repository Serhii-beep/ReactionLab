use crate::catalog_outcome::CatalogOutcome;

pub(crate) enum FetchAttempt {
    Settled(CatalogOutcome),
    Unanswered,
    Retryable,
    Busy { retry_after_seconds: f64 },
}
