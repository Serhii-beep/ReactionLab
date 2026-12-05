#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SelectAction {
    Toggle,
    Step(isize),
    First,
    Last,
    Commit,
    Close,
    Hover(usize),
    Pick(usize),
    Type(char),
}
