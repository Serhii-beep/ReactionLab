use std::sync::Arc;

use reaction_lab_render::ReactionScript;

#[derive(Clone, Debug)]
pub(crate) enum RunCommand {
    Start(Arc<ReactionScript>),
    Pause,
    Resume,
    Seek(f64),
    Stop,
}
