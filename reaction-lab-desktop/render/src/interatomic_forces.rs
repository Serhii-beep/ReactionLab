use crate::anti_bonding_weights::AntiBondingWeights;
use crate::bench_layout::BenchLayout;
use crate::bonding_picture::BondingPicture;
use crate::contact_rigidity::ContactRigidity;
use crate::core_repulsion::CoreRepulsion;
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;

pub(crate) struct InteratomicForces {
    reactant: BondingPicture,
    product: BondingPicture,
    reactant_gradient: Vec<f64>,
    product_gradient: Vec<f64>,
    cores: CoreRepulsion,
}

impl InteratomicForces {
    const FLOOR_RATE: f64 = 90.0 / MolecularSystem::TIME_UNITS_PER_SECOND;
    const CRITICAL_DAMPING: f64 = 2.0;

    pub(crate) fn new(
        system: &MolecularSystem,
        reactant: BondingPicture,
        product: BondingPicture,
        reactant_molecules: &[Molecule],
        product_molecules: &[Molecule],
    ) -> Self {
        let cores = CoreRepulsion::new(system, &reactant, &product, reactant_molecules, product_molecules);

        Self {
            reactant,
            product,
            reactant_gradient: vec![0.0; system.positions.len()],
            product_gradient: vec![0.0; system.positions.len()],
            cores,
        }
    }

    pub(crate) fn accumulate(
        &mut self,
        system: &mut MolecularSystem,
        product_weight: f64,
        rigidity: ContactRigidity,
        anti_bonding: AntiBondingWeights,
    ) {
        self.reactant_gradient.fill(0.0);
        self.product_gradient.fill(0.0);
        self.reactant.add_gradient(&system.positions, &mut self.reactant_gradient, anti_bonding.reactant);
        self.product.add_gradient(&system.positions, &mut self.product_gradient, anti_bonding.product);

        for (slot, force) in system.forces.iter_mut().enumerate() {
            *force -=
                (1.0 - product_weight) * self.reactant_gradient[slot] + product_weight * self.product_gradient[slot];
        }

        self.cores.accumulate(system, rigidity);
        Self::keep_above_floor(system);
    }

    fn keep_above_floor(system: &mut MolecularSystem) {
        for index in 0..system.atoms.len() {
            let height_slot = index * 3 + 1;
            let depth = system.atoms[index].radius + BenchLayout::FLOOR_CLEARANCE - system.positions[height_slot];

            if depth > 0.0 {
                system.forces[height_slot] += system.atoms[index].mass
                    * (Self::FLOOR_RATE * Self::FLOOR_RATE * depth
                        - Self::CRITICAL_DAMPING * Self::FLOOR_RATE * system.velocities[height_slot]);
            }
        }
    }
}
