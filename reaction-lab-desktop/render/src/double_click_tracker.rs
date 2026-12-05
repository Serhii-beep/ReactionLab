use glam::DVec2;

#[derive(Default)]
pub struct DoubleClickTracker {
    pressed_at: Option<DVec2>,
    dragged: bool,
    previous_press: Option<(DVec2, f64)>,
    press_count: u32,
}

impl DoubleClickTracker {
    const DRAG_SLOP: f64 = 4.0;
    const DOUBLE_CLICK_SECONDS: f64 = 0.5;
    const DOUBLE_CLICK_REACH: f64 = 2.0;

    pub fn press(&mut self, position: DVec2, seconds: f64) {
        let repeated = self.previous_press.is_some_and(|(previous, pressed_seconds)| {
            seconds - pressed_seconds <= Self::DOUBLE_CLICK_SECONDS
                && (position.x - previous.x).abs() <= Self::DOUBLE_CLICK_REACH
                && (position.y - previous.y).abs() <= Self::DOUBLE_CLICK_REACH
        });

        self.press_count = if repeated { self.press_count + 1 } else { 1 };
        self.previous_press = Some((position, seconds));
        self.pressed_at = Some(position);
        self.dragged = false;
    }

    pub fn move_pointer(&mut self, position: DVec2) {
        if let Some(pressed_at) = self.pressed_at
            && !self.dragged
        {
            self.dragged = pressed_at.distance(position) > Self::DRAG_SLOP;
        }
    }

    pub fn release(&mut self) -> bool {
        let double_click = self.pressed_at.take().is_some() && !self.dragged && self.press_count == 2;

        self.dragged = false;

        double_click
    }
}
