use reaction_lab_render::PhaseSpan;
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
pub(crate) struct PhaseSpanDescription {
    start: f64,
    end: f64,
}

impl From<PhaseSpanDescription> for PhaseSpan {
    fn from(span: PhaseSpanDescription) -> Self {
        Self { start: span.start, end: span.end }
    }
}
