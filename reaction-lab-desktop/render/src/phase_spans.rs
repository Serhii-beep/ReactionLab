use crate::PhaseSpan;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseSpans {
    pub approach: PhaseSpan,
    pub collision: PhaseSpan,
    pub bonds_break: PhaseSpan,
    pub transition_state: PhaseSpan,
    pub bonds_form: PhaseSpan,
    pub separation: PhaseSpan,
}
