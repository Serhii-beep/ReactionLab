use glam::DVec3;

use crate::UnitAtom;

#[derive(Clone, Copy)]
pub(crate) struct UnitExtent {
    pub(crate) center: DVec3,
    pub(crate) radius: f64,
    pub(crate) floor: f64,
}

impl UnitExtent {
    pub(crate) fn of<'a>(atoms: impl Iterator<Item = &'a UnitAtom> + Clone) -> Self {
        let mut center = DVec3::ZERO;
        let mut count = 0_u32;
        let mut radius: f64 = 0.0;
        let mut floor = f64::INFINITY;

        for atom in atoms.clone() {
            center += atom.position;
            count += 1;
        }

        center *= 1.0 / f64::from(count.max(1));

        for atom in atoms {
            radius = radius.max(atom.position.distance(center) + atom.radius);
            floor = floor.min(atom.position.y - atom.radius);
        }

        Self { center, radius, floor: if floor.is_finite() { floor } else { 0.0 } }
    }
}
