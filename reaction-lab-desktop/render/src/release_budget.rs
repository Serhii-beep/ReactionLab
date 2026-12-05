use glam::DVec3;

use crate::ReactionEnergetics;
use crate::bath_cooling::AIR_DRAG_PER_SECOND;
use crate::langevin_bath::LangevinBath;
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;
use crate::product_launch::ProductLaunch;
use crate::random_draws::RandomDraws;
use crate::three_math::{cross_of, normalized};

pub(crate) struct ReleaseBudget {
    pub(crate) flight_kilojoules_per_mole: f64,
    pub(crate) ringing_kilojoules_per_mole: f64,
}

impl ReleaseBudget {
    const RINGING_SHARE: f64 = 0.3;
    const ENDOTHERMIC_FLIGHT_SHARE_OF_BARRIER: f64 = 0.1;
    const ASSUMED_ACTIVATION_KILOJOULES_PER_MOLE: f64 = 120.0;
    const MIN_ACTIVATION_KILOJOULES_PER_MOLE: f64 = 10.0;
    const RINGING_FLOOR_PER_ATOM: f64 =
        1.5 * LangevinBath::BOLTZMANN_KILOJOULES_PER_MOLE_KELVIN * LangevinBath::BENCH_TEMPERATURE_KELVIN;
    const FLIGHT_SECONDS: f64 = 0.9;
    const SPIN_RATE: f64 = 3.2;
    const SPIN_FLOOR: f64 = 0.6;
    const SPIN_SPREAD: f64 = 0.8;
    const MAX_RINGING_SCALE: f64 = 2.0;

    pub(crate) fn of(energetics: &ReactionEnergetics, enthalpy_kilojoules_per_mole: f64, atom_count: usize) -> Self {
        let activation = energetics
            .activation_kilojoules_per_mole
            .unwrap_or(Self::ASSUMED_ACTIVATION_KILOJOULES_PER_MOLE)
            .max(Self::MIN_ACTIVATION_KILOJOULES_PER_MOLE);
        let released = (-enthalpy_kilojoules_per_mole).max(0.0);

        Self {
            flight_kilojoules_per_mole: if released > 0.0 {
                energetics.flight_share * released
            } else {
                Self::ENDOTHERMIC_FLIGHT_SHARE_OF_BARRIER * activation
            },
            ringing_kilojoules_per_mole: (Self::RINGING_SHARE * released)
                .max(Self::RINGING_FLOOR_PER_ATOM * atom_count as f64),
        }
    }

    pub(crate) fn launch_products(
        &self,
        system: &mut MolecularSystem,
        products: &[Molecule],
        product_rest: &[f64],
        draws: &mut RandomDraws,
    ) {
        let reach_seconds = (1.0 - (-AIR_DRAG_PER_SECOND * Self::FLIGHT_SECONDS).exp()) / AIR_DRAG_PER_SECOND;
        let launches: Vec<ProductLaunch> =
            products.iter().map(|molecule| ProductLaunch::of(system, molecule, product_rest, reach_seconds)).collect();
        let energy = launches.iter().fold(0.0, |sum, launch| {
            let velocity = launch.velocity;

            sum + 0.5
                * launch.molecule.mass
                * (velocity.x * velocity.x + velocity.y * velocity.y + velocity.z * velocity.z)
        });
        let scale = if energy > self.flight_kilojoules_per_mole {
            (self.flight_kilojoules_per_mole / energy).sqrt()
        } else {
            1.0
        };

        for launch in launches {
            let velocity = launch.velocity * scale - launch.drift;
            let spin = Self::spin_of(draws);

            for &index in &launch.molecule.atom_indices {
                let added = cross_of(spin, system.offset_of(index, launch.center)) + velocity;

                system.velocities[index * 3] += added.x;
                system.velocities[index * 3 + 1] += added.y;
                system.velocities[index * 3 + 2] += added.z;
            }
        }
    }

    pub(crate) fn ring_down(&self, system: &mut MolecularSystem, products: &[Molecule]) {
        let drifts: Vec<DVec3> = products
            .iter()
            .map(|molecule| system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.velocities))
            .collect();
        let internal = products
            .iter()
            .zip(&drifts)
            .fold(0.0, |sum, (molecule, &drift)| sum + Self::internal_energy_of(system, molecule, drift));
        let scale = if internal > 1e-9 {
            (self.ringing_kilojoules_per_mole / internal).sqrt().min(Self::MAX_RINGING_SCALE)
        } else {
            1.0
        };

        for (molecule, drift) in products.iter().zip(drifts) {
            for &index in &molecule.atom_indices {
                system.velocities[index * 3] = drift.x + (system.velocities[index * 3] - drift.x) * scale;
                system.velocities[index * 3 + 1] = drift.y + (system.velocities[index * 3 + 1] - drift.y) * scale;
                system.velocities[index * 3 + 2] = drift.z + (system.velocities[index * 3 + 2] - drift.z) * scale;
            }
        }
    }

    fn spin_of(draws: &mut RandomDraws) -> DVec3 {
        let x = draws.standard_normal();
        let y = draws.standard_normal();
        let z = draws.standard_normal();
        let axis = normalized(DVec3::new(x, y, z));

        axis * ((Self::SPIN_RATE * (Self::SPIN_FLOOR + Self::SPIN_SPREAD * draws.uniform()))
            / MolecularSystem::TIME_UNITS_PER_SECOND)
    }

    fn internal_energy_of(system: &MolecularSystem, molecule: &Molecule, drift: DVec3) -> f64 {
        let mut energy = 0.0;

        for &index in &molecule.atom_indices {
            let relative_x = system.velocities[index * 3] - drift.x;
            let relative_y = system.velocities[index * 3 + 1] - drift.y;
            let relative_z = system.velocities[index * 3 + 2] - drift.z;

            energy += 0.5
                * system.atoms[index].mass
                * (relative_x * relative_x + relative_y * relative_y + relative_z * relative_z);
        }

        energy
    }
}
