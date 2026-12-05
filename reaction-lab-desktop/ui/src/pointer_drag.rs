use crate::element_key::ElementKey;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PointerDrag {
    Selecting(ElementKey),
    Sliding(ElementKey),
    Scrollbar { container: ElementKey, start_top: f32, start_offset: f32 },
}
