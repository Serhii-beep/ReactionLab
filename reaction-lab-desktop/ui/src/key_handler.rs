use std::rc::Rc;

use crate::key_press::KeyPress;

pub type KeyHandler<Message> = Rc<dyn Fn(&KeyPress) -> Option<Message>>;
