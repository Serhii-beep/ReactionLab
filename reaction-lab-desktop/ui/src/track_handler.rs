use std::rc::Rc;

pub type TrackHandler<Message> = Rc<dyn Fn(Option<f32>) -> Message>;
