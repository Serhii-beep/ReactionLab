use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub(crate) enum ValenceStatus {
    Complete,
    NeedsBonds,
    TooManyBonds,
    Unchecked,
}
