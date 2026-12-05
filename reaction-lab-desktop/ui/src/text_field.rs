use std::rc::Rc;

use crate::rgba::Rgba;
use crate::text_style::TextStyle;

#[derive(Clone)]
pub struct TextField<Message> {
    pub value: String,
    pub placeholder: String,
    pub style: TextStyle,
    pub placeholder_color: Rgba,
    pub caret_color: Rgba,
    pub selection_color: Rgba,
    pub on_input: Rc<dyn Fn(String) -> Message>,
}

impl<Message> PartialEq for TextField<Message> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.placeholder == other.placeholder
            && self.style == other.style
            && self.placeholder_color == other.placeholder_color
    }
}
