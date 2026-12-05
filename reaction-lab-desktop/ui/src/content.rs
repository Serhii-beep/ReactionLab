use crate::drawing::Drawing;
use crate::icon_mark::IconMark;
use crate::text_block::TextBlock;
use crate::text_field::TextField;

#[derive(Clone)]
pub enum Content<Message> {
    Empty,
    Text(TextBlock),
    Icon(IconMark),
    Field(TextField<Message>),
    Drawing(Drawing),
}
