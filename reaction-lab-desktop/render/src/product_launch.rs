use glam::DVec3;

use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;
use crate::three_math::scaled_down;

pub(crate) struct ProductLaunch {
    pub(crate) molecule: Molecule,
    pub(crate) center: DVec3,
    pub(crate) drift: DVec3,
    pub(crate) velocity: DVec3,
}

impl ProductLaunch {
    pub(crate) fn of(system: &MolecularSystem, molecule: &Molecule, product_rest: &[f64], reach_seconds: f64) -> Self {
        let center = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.positions);
        let drift = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.velocities);
        let rest_center = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, product_rest);

        Self {
            molecule: molecule.clone(),
            center,
            drift,
            velocity: scaled_down(rest_center - center, reach_seconds * MolecularSystem::TIME_UNITS_PER_SECOND),
        }
    }
}
