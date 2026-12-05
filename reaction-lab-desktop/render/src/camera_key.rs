use glam::DVec3;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CameraKey {
    pub(crate) seconds: f64,
    pub(crate) target: DVec3,
    pub(crate) framed_radius: f64,
    pub(crate) azimuth_radians: f64,
    pub(crate) polar_radians: f64,
}

impl CameraKey {
    pub(crate) fn channel(&self, index: usize) -> f64 {
        match index {
            0 => self.target.x,
            1 => self.target.y,
            2 => self.target.z,
            3 => self.framed_radius,
            4 => self.polar_radians,
            _ => self.azimuth_radians,
        }
    }
}
