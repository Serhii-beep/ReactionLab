use crate::drawing::Drawing;
use crate::icon_mark::IconMark;
use crate::text_block::TextBlock;
use crate::text_field::TextField;

pub(crate) enum LaidOutContent<Message> {
    Empty,
    Text { block: TextBlock, hash: u64, width: Option<f32> },
    Icon(IconMark),
    Field(TextField<Message>),
    Drawing(Drawing),
}
