#[derive(Clone, Copy, Debug)]
pub(crate) enum TextNode {
    Block(usize),
    Field(usize),
}
