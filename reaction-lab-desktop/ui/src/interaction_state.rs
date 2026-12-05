use std::time::Instant;

use winit::keyboard::ModifiersState;

use crate::element_key::ElementKey;
use crate::pointer_drag::PointerDrag;

#[derive(Default)]
pub(crate) struct InteractionState {
    pub(crate) pointer: Option<(f32, f32)>,
    pub(crate) hovered: Vec<ElementKey>,
    pub(crate) hover_targets: Vec<ElementKey>,
    pub(crate) track_targets: Vec<ElementKey>,
    pub(crate) pressed: Option<ElementKey>,
    pub(crate) focused: Option<ElementKey>,
    pub(crate) focus_visible: bool,
    pub(crate) modifiers: ModifiersState,
    pub(crate) drag: Option<PointerDrag>,
    pub(crate) last_press: Option<(Instant, (f32, f32))>,
    pub(crate) click_count: u32,
}
