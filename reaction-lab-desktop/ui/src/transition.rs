#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub seconds: f32,
    pub easing: [f32; 4],
    pub delay_seconds: f32,
}

impl Transition {
    pub const STANDARD: [f32; 4] = [0.2, 0.0, 0.0, 1.0];
    pub const DECELERATE: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
    pub const ACCELERATE: [f32; 4] = [0.3, 0.0, 1.0, 1.0];

    pub const fn new(seconds: f32, easing: [f32; 4]) -> Self {
        Self { seconds, easing, delay_seconds: 0.0 }
    }

    pub const fn delayed(mut self, delay_seconds: f32) -> Self {
        self.delay_seconds = delay_seconds;

        self
    }

    pub fn eased(&self, progress: f32) -> f32 {
        let [first_x, first_y, second_x, second_y] = self.easing;
        let curve = |first: f32, second: f32, along: f32| {
            let rest = 1.0 - along;

            3.0 * rest * rest * along * first + 3.0 * rest * along * along * second + along * along * along
        };
        let mut low = 0.0;
        let mut high = 1.0;
        let mut along = progress;

        for _ in 0..24 {
            let position = curve(first_x, second_x, along);

            if (position - progress).abs() < 1e-5 {
                break;
            }

            if position < progress {
                low = along;
            } else {
                high = along;
            }

            along = (low + high) / 2.0;
        }

        curve(first_y, second_y, along)
    }
}
