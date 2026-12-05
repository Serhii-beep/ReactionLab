use glam::DVec2;

use crate::bench_click::BenchClick;

pub struct ClickTracker {
    pressed_at: Option<DVec2>,
    dragged: bool,
    previous_press: Option<(DVec2, f64)>,
    press_count: u32,
    double_click_seconds: f64,
}

impl Default for ClickTracker {
    fn default() -> Self {
        Self {
            pressed_at: None,
            dragged: false,
            previous_press: None,
            press_count: 0,
            double_click_seconds: Self::DEFAULT_DOUBLE_CLICK_SECONDS,
        }
    }
}

impl ClickTracker {
    const DRAG_SLOP: f64 = 4.0;
    const DEFAULT_DOUBLE_CLICK_SECONDS: f64 = 0.5;
    const DOUBLE_CLICK_REACH: f64 = 2.0;

    pub fn set_double_click_seconds(&mut self, seconds: f64) {
        self.double_click_seconds = seconds;
    }

    pub fn press(&mut self, position: DVec2, seconds: f64) {
        let repeated = self.previous_press.is_some_and(|(previous, pressed_seconds)| {
            seconds - pressed_seconds <= self.double_click_seconds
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

    pub fn is_pressed(&self) -> bool {
        self.pressed_at.is_some()
    }

    pub fn release(&mut self) -> Option<BenchClick> {
        let pressed_in_place = self.pressed_at.take().is_some() && !self.dragged;

        self.dragged = false;

        match self.press_count {
            1 if pressed_in_place => Some(BenchClick::Single),
            2 if pressed_in_place => Some(BenchClick::Double),
            _ => None,
        }
    }
}
