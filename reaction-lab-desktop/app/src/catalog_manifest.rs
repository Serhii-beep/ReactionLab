use serde::Deserialize;

use crate::catalog_documents::CatalogDocuments;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub(crate) struct CatalogManifest {
    pub(crate) release: String,
    pub(crate) version: String,
    pub(crate) documents: CatalogDocuments,
}
