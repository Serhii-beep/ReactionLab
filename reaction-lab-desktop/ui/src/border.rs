use crate::rgba::Rgba;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Border {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    pub color: Rgba,
}

impl Border {
    pub const fn all(width: f32, color: Rgba) -> Self {
        Self { top: width, right: width, bottom: width, left: width, color }
    }

    pub const fn bottom(width: f32, color: Rgba) -> Self {
        Self { top: 0.0, right: 0.0, bottom: width, left: 0.0, color }
    }

    pub const fn top(width: f32, color: Rgba) -> Self {
        Self { top: width, right: 0.0, bottom: 0.0, left: 0.0, color }
    }

    pub const fn left(width: f32, color: Rgba) -> Self {
        Self { top: 0.0, right: 0.0, bottom: 0.0, left: width, color }
    }

    pub fn widths(&self) -> [f32; 4] {
        [self.top, self.right, self.bottom, self.left]
    }
}
