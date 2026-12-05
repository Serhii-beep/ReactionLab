#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BaselineShift {
    #[default]
    Normal,
    Subscript,
    Superscript,
}
