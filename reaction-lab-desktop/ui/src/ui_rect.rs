#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiRect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl UiRect {
    pub const fn new(left: f32, top: f32, width: f32, height: f32) -> Self {
        Self { left, top, width, height }
    }

    pub fn right(&self) -> f32 {
        self.left + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.top + self.height
    }

    pub fn center_left(&self) -> f32 {
        self.left + self.width / 2.0
    }

    pub fn center_top(&self) -> f32 {
        self.top + self.height / 2.0
    }

    pub fn contains(&self, left: f32, top: f32) -> bool {
        left >= self.left && left < self.right() && top >= self.top && top < self.bottom()
    }

    pub fn intersection(&self, other: &Self) -> Self {
        let left = self.left.max(other.left);
        let top = self.top.max(other.top);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());

        Self { left, top, width: (right - left).max(0.0), height: (bottom - top).max(0.0) }
    }

    pub fn expanded(&self, amount: f32) -> Self {
        Self {
            left: self.left - amount,
            top: self.top - amount,
            width: self.width + 2.0 * amount,
            height: self.height + 2.0 * amount,
        }
    }

    pub fn moved(&self, left: f32, top: f32) -> Self {
        Self { left: self.left + left, top: self.top + top, ..*self }
    }

    pub fn scaled(&self, factor: f32) -> Self {
        Self {
            left: self.left * factor,
            top: self.top * factor,
            width: self.width * factor,
            height: self.height * factor,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }
}
