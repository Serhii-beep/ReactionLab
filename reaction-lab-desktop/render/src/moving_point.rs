use glam::DVec3;

use crate::moving_place::MovingPlace;

#[derive(Clone, Copy, Debug)]
pub(crate) struct MovingPoint {
    pub(crate) place: MovingPlace,
    pub(crate) resting: DVec3,
}
