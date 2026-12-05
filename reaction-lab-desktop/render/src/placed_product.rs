use glam::DVec3;

use crate::molecule::Molecule;

pub(crate) struct PlacedProduct {
    pub(crate) molecule: Molecule,
    pub(crate) center: DVec3,
    pub(crate) shape: Vec<DVec3>,
    pub(crate) atom_positions: Vec<DVec3>,
    pub(crate) reach: f64,
}

impl PlacedProduct {
    pub(crate) fn place_atoms(&mut self) {
        for (position, offset) in self.atom_positions.iter_mut().zip(&self.shape) {
            *position = self.center + *offset;
        }
    }
}
