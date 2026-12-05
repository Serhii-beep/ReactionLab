#[derive(Clone, Copy, Debug)]
pub(crate) struct ColorMatchingLobe {
    pub(crate) weight: f64,
    pub(crate) peak_nanometers: f64,
    pub(crate) width_below_nanometers: f64,
    pub(crate) width_above_nanometers: f64,
}

impl ColorMatchingLobe {
    pub(crate) const X: [Self; 3] = [
        Self::new(1.056, 599.8, 37.9, 31.0),
        Self::new(0.362, 442.0, 16.0, 26.7),
        Self::new(-0.065, 501.1, 20.4, 26.2),
    ];
    pub(crate) const Y: [Self; 2] = [Self::new(0.821, 568.8, 46.9, 40.5), Self::new(0.286, 530.9, 16.3, 31.1)];
    pub(crate) const Z: [Self; 2] = [Self::new(1.217, 437.0, 11.8, 36.0), Self::new(0.681, 459.0, 26.0, 13.8)];

    pub(crate) fn sum_at(lobes: &[Self], nanometers: f64) -> f64 {
        lobes.iter().fold(0.0, |sum, lobe| {
            let width = if nanometers < lobe.peak_nanometers {
                lobe.width_below_nanometers
            } else {
                lobe.width_above_nanometers
            };
            let deviation = (nanometers - lobe.peak_nanometers) / width;

            sum + lobe.weight * (-0.5 * (deviation * deviation)).exp()
        })
    }

    const fn new(weight: f64, peak_nanometers: f64, width_below_nanometers: f64, width_above_nanometers: f64) -> Self {
        Self { weight, peak_nanometers, width_below_nanometers, width_above_nanometers }
    }
}
