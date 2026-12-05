use std::rc::Rc;

use winit::window::CursorIcon;

use crate::key_handler::KeyHandler;
use crate::slide_handler::SlideHandler;
use crate::track_handler::TrackHandler;

#[derive(Clone)]
pub struct Behavior<Message> {
    pub on_click: Option<Message>,
    pub on_hover: Option<Rc<dyn Fn(bool) -> Message>>,
    pub on_key: Option<KeyHandler<Message>>,
    pub on_dismiss: Option<Message>,
    pub on_slide: Option<SlideHandler<Message>>,
    pub slide_inset: f32,
    pub on_track: Option<TrackHandler<Message>>,
    pub focusable: bool,
    pub autofocus: bool,
    pub disabled: bool,
    pub modal: bool,
    pub scrolls: bool,
    pub pointer_through: bool,
    pub cursor: Option<CursorIcon>,
}

impl<Message> Default for Behavior<Message> {
    fn default() -> Self {
        Self {
            on_click: None,
            on_hover: None,
            on_key: None,
            on_dismiss: None,
            on_slide: None,
            slide_inset: 0.0,
            on_track: None,
            focusable: false,
            autofocus: false,
            disabled: false,
            modal: false,
            scrolls: false,
            pointer_through: false,
            cursor: None,
        }
    }
}

impl<Message> Behavior<Message> {
    pub fn interactive(&self) -> bool {
        !self.disabled
            && (self.on_click.is_some()
                || self.focusable
                || self.on_hover.is_some()
                || self.on_slide.is_some()
                || self.on_track.is_some())
    }
}
