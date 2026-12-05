#[derive(Default)]
pub(crate) struct LensShift {
    viewport_width: f64,
    viewport_height: f64,
    target_covered_pixels: f64,
    shown_covered_pixels: f64,
}

impl LensShift {
    const SHIFT_RATE_PER_SECOND: f64 = 10.0;
    const SETTLED_PIXELS: f64 = 0.5;
    const SMALLEST_HEIGHT_SHARE: f64 = 0.3;

    pub(crate) fn target_height_share(&self) -> f64 {
        self.height_share_of(self.target_covered_pixels)
    }

    pub(crate) fn shown_height_share(&self) -> f64 {
        self.height_share_of(self.shown_covered_pixels)
    }

    pub(crate) fn shift_pixels(&self) -> f64 {
        ((1.0 - self.shown_height_share()) * self.viewport_height) / 2.0
    }

    pub(crate) fn set_viewport_size(&mut self, width: f64, height: f64) -> bool {
        let changed = width != self.viewport_width || height != self.viewport_height;

        self.viewport_width = width;
        self.viewport_height = height;

        changed
    }

    pub(crate) fn cover(&mut self, covered_pixels: f64, animated: bool) -> bool {
        self.target_covered_pixels = covered_pixels;

        if animated {
            return false;
        }

        self.shown_covered_pixels = covered_pixels;

        true
    }

    pub(crate) fn update(&mut self, delta_seconds: f64) -> bool {
        if self.shown_covered_pixels == self.target_covered_pixels {
            return false;
        }

        let settled = (self.target_covered_pixels - self.shown_covered_pixels).abs() < Self::SETTLED_PIXELS;

        self.shown_covered_pixels = if settled {
            self.target_covered_pixels
        } else {
            let amount = 1.0 - (-Self::SHIFT_RATE_PER_SECOND * delta_seconds).exp();

            (1.0 - amount) * self.shown_covered_pixels + amount * self.target_covered_pixels
        };

        true
    }

    fn height_share_of(&self, covered_pixels: f64) -> f64 {
        if self.viewport_height > 0.0 {
            (1.0 - covered_pixels / self.viewport_height).max(Self::SMALLEST_HEIGHT_SHARE)
        } else {
            1.0
        }
    }
}
