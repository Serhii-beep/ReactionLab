use reaction_lab_ui::{ElementKey, UiRect};

pub(crate) struct SelectPopup {
    pub(crate) key: ElementKey,
    pub(crate) label: String,
    pub(crate) labels: Vec<String>,
    pub(crate) selected: Option<usize>,
    pub(crate) trigger: UiRect,
    pub(crate) window: (f32, f32),
}
