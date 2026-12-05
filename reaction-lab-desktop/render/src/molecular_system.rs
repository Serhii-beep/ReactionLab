use glam::DVec3;

use crate::simulated_atom::SimulatedAtom;
use crate::spring_pull::SpringPull;

pub(crate) struct MolecularSystem {
    pub(crate) atoms: Vec<SimulatedAtom>,
    pub(crate) positions: Vec<f64>,
    pub(crate) velocities: Vec<f64>,
    pub(crate) forces: Vec<f64>,
}

impl MolecularSystem {
    pub(crate) const TIME_UNITS_PER_SECOND: f64 = 0.42;

    pub(crate) fn new(atoms: Vec<SimulatedAtom>, rest: &[f64]) -> Self {
        Self { atoms, positions: rest.to_vec(), velocities: vec![0.0; rest.len()], forces: vec![0.0; rest.len()] }
    }

    pub(crate) fn mass_weighted_mean_of(&self, atom_indices: &[usize], mass: f64, source: &[f64]) -> DVec3 {
        Self::mass_weighted_mean_over(&self.atoms, atom_indices, mass, source)
    }

    pub(crate) fn mass_weighted_mean_over(
        atoms: &[SimulatedAtom],
        atom_indices: &[usize],
        mass: f64,
        source: &[f64],
    ) -> DVec3 {
        let mut target = DVec3::ZERO;

        for &index in atom_indices {
            let share = atoms[index].mass / mass;

            target.x += source[index * 3] * share;
            target.y += source[index * 3 + 1] * share;
            target.z += source[index * 3 + 2] * share;
        }

        target
    }

    pub(crate) fn accelerate(&mut self, atom_indices: &[usize], acceleration: DVec3, weight: f64) {
        for &index in atom_indices {
            let mass = self.atoms[index].mass * weight;

            self.forces[index * 3] += mass * acceleration.x;
            self.forces[index * 3 + 1] += mass * acceleration.y;
            self.forces[index * 3 + 2] += mass * acceleration.z;
        }
    }

    pub(crate) fn pull_toward(&mut self, index: usize, goal: DVec3, spring: &SpringPull) {
        let mass = self.atoms[index].mass.max(spring.min_pulled_mass) * spring.weight;
        let stiffness = spring.omega * spring.omega;
        let friction = spring.damping * spring.omega;
        let slot = index * 3;

        self.forces[slot] +=
            mass * (stiffness * (goal.x - self.positions[slot]) - friction * (self.velocities[slot] - spring.drift.x));
        self.forces[slot + 1] += mass
            * (stiffness * (goal.y - self.positions[slot + 1])
                - friction * (self.velocities[slot + 1] - spring.drift.y));
        self.forces[slot + 2] += mass
            * (stiffness * (goal.z - self.positions[slot + 2])
                - friction * (self.velocities[slot + 2] - spring.drift.z));
    }

    pub(crate) fn offset_of(&self, index: usize, center: DVec3) -> DVec3 {
        DVec3::new(
            self.positions[index * 3] - center.x,
            self.positions[index * 3 + 1] - center.y,
            self.positions[index * 3 + 2] - center.z,
        )
    }

    pub(crate) fn total_force(&self) -> DVec3 {
        let mut total = DVec3::ZERO;

        for slot in (0..self.forces.len()).step_by(3) {
            total.x += self.forces[slot];
            total.y += self.forces[slot + 1];
            total.z += self.forces[slot + 2];
        }

        total
    }
}
