use crate::icon_name::IconName;
use crate::rgba::Rgba;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconMark {
    pub name: IconName,
    pub size: f32,
    pub color: Option<Rgba>,
}

impl IconMark {
    pub const fn new(name: IconName, size: f32) -> Self {
        Self { name, size, color: None }
    }

    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);

        self
    }
}
