#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiSettings {
    pub reduced_motion: bool,
    pub wheel_lines: f32,
    pub double_click_seconds: f32,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self { reduced_motion: false, wheel_lines: 3.0, double_click_seconds: 0.5 }
    }
}
