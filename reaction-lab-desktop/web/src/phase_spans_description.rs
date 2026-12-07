use reaction_lab_render::PhaseSpans;
use serde::Deserialize;

use crate::phase_span_description::PhaseSpanDescription;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PhaseSpansDescription {
    approach: PhaseSpanDescription,
    collision: PhaseSpanDescription,
    bonds_break: PhaseSpanDescription,
    transition_state: PhaseSpanDescription,
    bonds_form: PhaseSpanDescription,
    separation: PhaseSpanDescription,
}

impl From<PhaseSpansDescription> for PhaseSpans {
    fn from(spans: PhaseSpansDescription) -> Self {
        Self {
            approach: spans.approach.into(),
            collision: spans.collision.into(),
            bonds_break: spans.bonds_break.into(),
            transition_state: spans.transition_state.into(),
            bonds_form: spans.bonds_form.into(),
            separation: spans.separation.into(),
        }
    }
}
