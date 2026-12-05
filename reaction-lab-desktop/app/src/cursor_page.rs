use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CursorPage<Item> {
    pub(crate) items: Vec<Item>,
    pub(crate) next_cursor: Option<String>,
    pub(crate) has_more: bool,
}

impl<Item> Default for CursorPage<Item> {
    fn default() -> Self {
        Self { items: Vec::new(), next_cursor: None, has_more: false }
    }
}
