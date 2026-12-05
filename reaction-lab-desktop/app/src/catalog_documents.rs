use std::collections::HashMap;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct CatalogDocuments {
    pub(crate) elements: HashMap<String, String>,
    pub(crate) reference: String,
}
