use crate::catalog_reply::CatalogReply;

pub(crate) enum AppEvent {
    Access(accesskit_winit::Event),
    Catalog(CatalogReply),
}

impl From<accesskit_winit::Event> for AppEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Access(event)
    }
}
