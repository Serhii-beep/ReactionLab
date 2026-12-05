use crate::ActivationSource;
use crate::ReactionEnergetics;
use crate::bath_cooling::energy_kept_at;
use crate::dynamics_schedule::DynamicsSchedule;
use crate::easing::smooth_progress_between;
use crate::langevin_bath::LangevinBath;
use crate::matter::FLAME_CEILING_KELVIN;
use crate::molecule::Molecule;
use crate::release_shares::ReleaseShares;

pub(crate) struct EnergyLedger {
    schedule: DynamicsSchedule,
    ambient_kelvin: f64,
    activation_shares: Vec<f64>,
    release_shares: ReleaseShares,
}

impl EnergyLedger {
    const DULONG_PETIT_KILOJOULES_PER_MOLE_KELVIN: f64 = 3.0 * LangevinBath::BOLTZMANN_KILOJOULES_PER_MOLE_KELVIN;
    const RELEASE_HALF_WIDTH_SECONDS: f64 = 0.06;
    const SPREAD_TIME_CONSTANT_SECONDS: f64 = 0.15;

    pub(crate) fn new(
        schedule: DynamicsSchedule,
        energetics: &ReactionEnergetics,
        breaking_atom_indices: &[usize],
        forming_atom_indices: &[usize],
        product_unit_ids: &[String],
        ambient_kelvin: f64,
    ) -> Self {
        Self {
            schedule,
            ambient_kelvin,
            activation_shares: Self::activation_shares_of(
                energetics,
                breaking_atom_indices,
                forming_atom_indices,
                product_unit_ids.len(),
            ),
            release_shares: Self::release_shares_of(energetics, forming_atom_indices, product_unit_ids),
        }
    }

    pub(crate) fn temperature_kelvin_at(&self, atom_index: usize, seconds: f64) -> f64 {
        Self::kelvin_heated_by(self.energy_at(atom_index, seconds), 1, self.ambient_kelvin).min(FLAME_CEILING_KELVIN)
    }

    pub(crate) fn kelvin_heated_by(kilojoules_per_mole: f64, atom_count: usize, start_kelvin: f64) -> f64 {
        start_kelvin + kilojoules_per_mole / (atom_count as f64 * Self::DULONG_PETIT_KILOJOULES_PER_MOLE_KELVIN)
    }

    fn energy_at(&self, atom_index: usize, seconds: f64) -> f64 {
        let schedule = &self.schedule;
        let activation = self.activation_shares[atom_index]
            * smooth_progress_between(schedule.collision_start_seconds, schedule.switch_start_seconds, seconds);
        let release_progress = smooth_progress_between(
            schedule.release_seconds - Self::RELEASE_HALF_WIDTH_SECONDS,
            schedule.release_seconds + Self::RELEASE_HALF_WIDTH_SECONDS,
            seconds,
        );

        if release_progress == 0.0 {
            return activation;
        }

        let spread = 1.0 - (-(seconds - schedule.release_seconds).max(0.0) / Self::SPREAD_TIME_CONSTANT_SECONDS).exp();
        let carried = self.release_shares.at_forming_bonds[atom_index] * (1.0 - spread)
            + self.release_shares.across_molecule[atom_index] * spread;

        activation * (1.0 - release_progress) + carried * energy_kept_at(schedule, seconds) * release_progress
    }

    fn thermal_activation_of(energetics: &ReactionEnergetics) -> f64 {
        if energetics.activation_source == ActivationSource::Heat && !energetics.in_water {
            energetics.activation_kilojoules_per_mole.unwrap_or(0.0)
        } else {
            0.0
        }
    }

    fn released_heat_of(energetics: &ReactionEnergetics) -> f64 {
        energetics
            .shown_enthalpy()
            .map_or(0.0, |enthalpy| (Self::thermal_activation_of(energetics) - enthalpy).max(0.0))
    }

    fn activation_shares_of(
        energetics: &ReactionEnergetics,
        breaking_atom_indices: &[usize],
        forming_atom_indices: &[usize],
        atom_count: usize,
    ) -> Vec<f64> {
        let mut shares = vec![0.0; atom_count];
        let takers = if breaking_atom_indices.is_empty() { forming_atom_indices } else { breaking_atom_indices };
        let activation = Self::thermal_activation_of(energetics);

        for &atom_index in takers {
            shares[atom_index] = activation / takers.len() as f64;
        }

        shares
    }

    fn release_shares_of(
        energetics: &ReactionEnergetics,
        forming_atom_indices: &[usize],
        product_unit_ids: &[String],
    ) -> ReleaseShares {
        let atom_count = product_unit_ids.len();
        let released = Self::released_heat_of(energetics);

        if energetics.shown_enthalpy().unwrap_or(0.0) > 0.0 {
            let even_shares = vec![released / atom_count as f64; atom_count];

            return ReleaseShares { at_forming_bonds: even_shares.clone(), across_molecule: even_shares };
        }

        let mut at_forming_bonds = vec![0.0; atom_count];
        let mut across_molecule = vec![0.0; atom_count];

        for (_, atom_indices) in Molecule::atom_indices_by_unit_id(product_unit_ids) {
            let forming: Vec<usize> =
                atom_indices.iter().copied().filter(|atom_index| forming_atom_indices.contains(atom_index)).collect();
            let share = if forming_atom_indices.is_empty() {
                (released * atom_indices.len() as f64) / atom_count as f64
            } else {
                (released * forming.len() as f64) / forming_atom_indices.len() as f64
            };
            let first_holders = if forming.is_empty() { &atom_indices } else { &forming };

            for &atom_index in first_holders {
                at_forming_bonds[atom_index] = share / first_holders.len() as f64;
            }

            for &atom_index in &atom_indices {
                across_molecule[atom_index] = share / atom_indices.len() as f64;
            }
        }

        ReleaseShares { at_forming_bonds, across_molecule }
    }
}
