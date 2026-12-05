pub struct UiResponse<Message> {
    pub messages: Vec<Message>,
    pub consumed: bool,
    pub redraw: bool,
}

impl<Message> Default for UiResponse<Message> {
    fn default() -> Self {
        Self { messages: Vec::new(), consumed: false, redraw: false }
    }
}
