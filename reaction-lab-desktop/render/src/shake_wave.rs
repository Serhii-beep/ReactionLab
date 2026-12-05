#[derive(Clone, Copy, Debug)]
pub(crate) struct ShakeWave {
    pub(crate) hertz: f64,
    pub(crate) phase_radians: f64,
    pub(crate) weight: f64,
}

impl ShakeWave {
    pub(crate) const ALONG_X: [Self; 2] = [Self::new(17.0, 0.0, 1.0), Self::new(29.0, 1.3, 0.5)];
    pub(crate) const ALONG_Y: [Self; 2] = [Self::new(13.0, 0.7, 1.0), Self::new(23.0, 2.1, 0.5)];
    pub(crate) const ALONG_Z: [Self; 1] = [Self::new(19.0, 2.9, 1.0)];

    pub(crate) fn sum_at(waves: &[Self], seconds: f64) -> f64 {
        waves.iter().fold(0.0, |sum, wave| {
            sum + wave.weight * (2.0 * std::f64::consts::PI * wave.hertz * seconds + wave.phase_radians).sin()
        })
    }

    const fn new(hertz: f64, phase_radians: f64, weight: f64) -> Self {
        Self { hertz, phase_radians, weight }
    }
}
