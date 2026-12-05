use crate::bonding_picture::BondingPicture;
use crate::contact_rigidity::ContactRigidity;
use crate::molecular_system::MolecularSystem;
use crate::molecule::Molecule;
use crate::molecule_grouping::MoleculeGrouping;
use crate::molecule_side::MoleculeSide;
use crate::repulsion_pairs::RepulsionPairs;

pub(crate) struct CoreRepulsion {
    pairs: RepulsionPairs,
    near_pair_indices: Vec<usize>,
    positions_at_build: Vec<f64>,
    reactant_grouping: MoleculeGrouping,
    product_grouping: MoleculeGrouping,
}

impl CoreRepulsion {
    const NEIGHBOR_MARGIN: f64 = 1.0;
    const REBUILD_DISTANCE_SQUARED: f64 = (Self::NEIGHBOR_MARGIN / 2.0) * (Self::NEIGHBOR_MARGIN / 2.0);

    pub(crate) fn new(
        system: &MolecularSystem,
        reactant: &BondingPicture,
        product: &BondingPicture,
        reactant_molecules: &[Molecule],
        product_molecules: &[Molecule],
    ) -> Self {
        let pairs = RepulsionPairs::of(system, reactant, product);
        let mut repulsion = Self {
            near_pair_indices: Vec::with_capacity(pairs.len()),
            positions_at_build: vec![0.0; system.positions.len()],
            reactant_grouping: MoleculeGrouping::of(&system.atoms, reactant_molecules),
            product_grouping: MoleculeGrouping::of(&system.atoms, product_molecules),
            pairs,
        };

        repulsion.build_near_list(&system.positions);

        repulsion
    }

    pub(crate) fn accumulate(&mut self, system: &mut MolecularSystem, rigidity: ContactRigidity) {
        if self.moved_past_margin(&system.positions) {
            self.build_near_list(&system.positions);
        }

        let grouping = match rigidity.grouping {
            MoleculeSide::Reactants => &mut self.reactant_grouping,
            MoleculeSide::Products => &mut self.product_grouping,
        };

        grouping.push_by_molecule.fill(0.0);

        for &pair_index in &self.near_pair_indices {
            self.pairs.push(pair_index, grouping, rigidity.whole_molecule_share, system);
        }

        for index in 0..grouping.molecule_index_by_atom.len() {
            let molecule = grouping.molecule_index_by_atom[index];

            for axis in 0..3 {
                system.forces[index * 3 + axis] +=
                    grouping.mass_share_by_atom[index] * grouping.push_by_molecule[molecule * 3 + axis];
            }
        }
    }

    fn build_near_list(&mut self, positions: &[f64]) {
        self.near_pair_indices.clear();

        for pair_index in 0..self.pairs.len() {
            let checked_reach = self.pairs.molecule_reach(pair_index) + Self::NEIGHBOR_MARGIN;

            if self.pairs.separation_squared(positions, pair_index) < checked_reach * checked_reach {
                self.near_pair_indices.push(pair_index);
            }
        }

        self.positions_at_build.copy_from_slice(positions);
    }

    fn moved_past_margin(&self, positions: &[f64]) -> bool {
        (0..positions.len()).step_by(3).any(|slot| {
            let moved_x = positions[slot] - self.positions_at_build[slot];
            let moved_y = positions[slot + 1] - self.positions_at_build[slot + 1];
            let moved_z = positions[slot + 2] - self.positions_at_build[slot + 2];

            moved_x * moved_x + moved_y * moved_y + moved_z * moved_z > Self::REBUILD_DISTANCE_SQUARED
        })
    }
}
