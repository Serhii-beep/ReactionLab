use crate::palette_choice::PaletteChoice;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PaletteOption {
    pub(crate) choice: PaletteChoice,
    pub(crate) label: String,
    pub(crate) group: String,
}
