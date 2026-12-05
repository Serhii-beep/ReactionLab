use std::rc::Rc;

use crate::slide_phase::SlidePhase;

pub type SlideHandler<Message> = Rc<dyn Fn(f32, SlidePhase) -> Message>;
