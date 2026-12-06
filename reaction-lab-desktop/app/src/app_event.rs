use crate::catalog_reply::CatalogReply;
use crate::engine_reply::EngineReply;
use crate::update_reply::UpdateReply;

pub(crate) enum AppEvent {
    Access(accesskit_winit::Event),
    Catalog(CatalogReply),
    Engine(EngineReply),
    Update(UpdateReply),
}

impl From<accesskit_winit::Event> for AppEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Access(event)
    }
}
