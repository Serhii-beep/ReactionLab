#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LevelOfDetail {
    Low,
    Medium,
    High,
}

impl LevelOfDetail {
    pub(crate) const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];
    const HIGH_PIXELS: f64 = 20.0;
    const MEDIUM_PIXELS: f64 = 8.0;

    pub(crate) fn for_pixels(pixels: f64) -> Self {
        if pixels >= Self::HIGH_PIXELS {
            Self::High
        } else if pixels >= Self::MEDIUM_PIXELS {
            Self::Medium
        } else {
            Self::Low
        }
    }

    pub(crate) fn cylinder_segments(self) -> u16 {
        match self {
            Self::High => 32,
            Self::Medium => 16,
            Self::Low => 8,
        }
    }
}
