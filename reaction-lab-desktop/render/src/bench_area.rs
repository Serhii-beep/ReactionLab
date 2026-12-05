#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BenchArea {
    pub surface_width: u32,
    pub surface_height: u32,
    pub top: u32,
}

impl BenchArea {
    pub fn whole(surface_width: u32, surface_height: u32) -> Self {
        Self { surface_width, surface_height, top: 0 }
    }

    pub fn width(&self) -> u32 {
        self.surface_width.max(1)
    }

    pub fn height(&self) -> u32 {
        self.surface_height.saturating_sub(self.top).max(1)
    }
}
