#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GridStep {
    Left,
    Right,
    Up,
    Down,
    RowStart,
    RowEnd,
}
