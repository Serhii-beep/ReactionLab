use glam::DVec2;

use crate::pointer_id::PointerId;

pub(crate) struct ActivePointer {
    pub(crate) id: PointerId,
    pub(crate) position: DVec2,
}
