use crate::held_mouse_buttons::HeldMouseButtons;

#[derive(Clone, Copy, Default)]
pub(crate) struct DragActions {
    pub(crate) rotate: bool,
    pub(crate) dolly: bool,
    pub(crate) pinch: bool,
    pub(crate) truck: bool,
}

impl DragActions {
    pub(crate) fn for_buttons(held: HeldMouseButtons) -> Self {
        Self { rotate: held.left, dolly: held.middle, pinch: false, truck: held.right }
    }

    pub(crate) fn for_fingers(count: usize) -> Self {
        match count {
            1 => Self { rotate: true, ..Self::default() },
            2 => Self { pinch: true, truck: true, ..Self::default() },
            3 => Self { truck: true, ..Self::default() },
            _ => Self::default(),
        }
    }
}
