use glam::DVec3;

pub(crate) struct FirstContact {
    pub(crate) start_shape: Vec<DVec3>,
    pub(crate) formed_shape: Vec<DVec3>,
    pub(crate) hold_point: DVec3,
}
