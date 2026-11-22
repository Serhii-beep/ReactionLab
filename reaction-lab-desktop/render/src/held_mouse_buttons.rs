use crate::MouseButton;

#[derive(Clone, Copy, Default)]
pub(crate) struct HeldMouseButtons {
    pub(crate) left: bool,
    pub(crate) middle: bool,
    pub(crate) right: bool,
}

impl HeldMouseButtons {
    pub(crate) fn with(self, button: MouseButton, held: bool) -> Self {
        match button {
            MouseButton::Left => Self { left: held, ..self },
            MouseButton::Middle => Self { middle: held, ..self },
            MouseButton::Right => Self { right: held, ..self },
        }
    }

    pub(crate) fn holds(self, button: MouseButton) -> bool {
        match button {
            MouseButton::Left => self.left,
            MouseButton::Middle => self.middle,
            MouseButton::Right => self.right,
        }
    }

    pub(crate) fn is_empty(self) -> bool {
        !self.left && !self.middle && !self.right
    }
}
