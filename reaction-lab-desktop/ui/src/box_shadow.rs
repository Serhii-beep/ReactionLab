use crate::rgba::Rgba;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxShadow {
    pub offset_left: f32,
    pub offset_top: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
}

impl BoxShadow {
    pub const fn new(offset_top: f32, blur: f32, spread: f32, color: Rgba) -> Self {
        Self { offset_left: 0.0, offset_top, blur, spread, color }
    }

    pub const fn ring(spread: f32, color: Rgba) -> Self {
        Self { offset_left: 0.0, offset_top: 0.0, blur: 0.0, spread, color }
    }
}
