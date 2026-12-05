use crate::bath_setting::BathSetting;
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;
use crate::random_draws::RandomDraws;

pub(crate) struct LangevinBath {
    drift: Vec<f64>,
    noise: Vec<f64>,
}

impl LangevinBath {
    pub(crate) const BOLTZMANN_KILOJOULES_PER_MOLE_KELVIN: f64 = 0.0083145;
    pub(crate) const BENCH_TEMPERATURE_KELVIN: f64 = 400.0;

    pub(crate) fn new(system: &MolecularSystem) -> Self {
        Self { drift: vec![0.0; system.velocities.len()], noise: vec![0.0; system.velocities.len()] }
    }

    pub(crate) fn thermalize(
        &mut self,
        system: &mut MolecularSystem,
        setting: BathSetting,
        molecules_keeping_drift: &[Molecule],
        step_seconds: f64,
        draws: &mut RandomDraws,
    ) {
        let keep = (-setting.friction_per_second * step_seconds).exp();

        self.draw_noise(system, setting.temperature_kelvin, (1.0 - keep * keep).sqrt(), draws);
        self.keep_drifts(system, molecules_keeping_drift);

        for (slot, velocity) in system.velocities.iter_mut().enumerate() {
            *velocity = self.drift[slot] + keep * (*velocity - self.drift[slot]) + self.noise[slot];
        }
    }

    fn draw_noise(
        &mut self,
        system: &MolecularSystem,
        temperature_kelvin: f64,
        noise_share: f64,
        draws: &mut RandomDraws,
    ) {
        for (index, atom) in system.atoms.iter().enumerate() {
            let spread =
                ((Self::BOLTZMANN_KILOJOULES_PER_MOLE_KELVIN * temperature_kelvin) / atom.mass).sqrt() * noise_share;

            for axis in 0..3 {
                self.noise[index * 3 + axis] = spread * draws.standard_normal();
            }
        }
    }

    fn keep_drifts(&mut self, system: &MolecularSystem, molecules: &[Molecule]) {
        self.drift.fill(0.0);

        for molecule in molecules {
            let molecule_drift =
                system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &system.velocities);
            let molecule_noise = system.mass_weighted_mean_of(&molecule.atom_indices, molecule.mass, &self.noise);

            for &index in &molecule.atom_indices {
                self.drift[index * 3] = molecule_drift.x;
                self.drift[index * 3 + 1] = molecule_drift.y;
                self.drift[index * 3 + 2] = molecule_drift.z;
                self.noise[index * 3] -= molecule_noise.x;
                self.noise[index * 3 + 1] -= molecule_noise.y;
                self.noise[index * 3 + 2] -= molecule_noise.z;
            }
        }
    }
}
