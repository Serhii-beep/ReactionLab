use std::collections::{HashMap, HashSet};

use crate::bonding_picture::BondingPicture;
use crate::molecular_system::MolecularSystem;
use crate::molecule_grouping::MoleculeGrouping;

pub(crate) struct RepulsionPairs {
    first_atoms: Vec<usize>,
    second_atoms: Vec<usize>,
    atom_reaches: Vec<f64>,
    molecule_reaches: Vec<f64>,
    stiffnesses: Vec<f64>,
}

impl RepulsionPairs {
    pub(crate) const CORE_RATE: f64 = 90.0 / MolecularSystem::TIME_UNITS_PER_SECOND;
    const CORE_REACH_SHARE: f64 = 0.6;
    const CONTACT_REACH_SHARE: f64 = 0.82;
    const MIN_DISTANCE: f64 = 1e-9;

    pub(crate) fn of(system: &MolecularSystem, reactant: &BondingPicture, product: &BondingPicture) -> Self {
        let bonded_in_either: HashSet<usize> = reactant
            .bonds
            .iter()
            .chain(&product.bonds)
            .map(|bond| BondingPicture::pair_key(bond.first, bond.second))
            .collect();
        let mut product_rest_length_by_pair: HashMap<usize, f64> = HashMap::new();

        for bond in &product.bonds {
            product_rest_length_by_pair.insert(BondingPicture::pair_key(bond.first, bond.second), bond.rest_length);
        }

        let atoms = &system.atoms;
        let pair_count = atoms.len() * atoms.len().saturating_sub(1) / 2;
        let mut pairs = Self {
            first_atoms: Vec::with_capacity(pair_count),
            second_atoms: Vec::with_capacity(pair_count),
            atom_reaches: Vec::with_capacity(pair_count),
            molecule_reaches: Vec::with_capacity(pair_count),
            stiffnesses: Vec::with_capacity(pair_count),
        };

        for first in 0..atoms.len() {
            for second in first + 1..atoms.len() {
                let key = BondingPicture::pair_key(first, second);
                let radius_sum = atoms[first].radius + atoms[second].radius;
                let reduced_mass = (atoms[first].mass * atoms[second].mass) / (atoms[first].mass + atoms[second].mass);
                let reach_share =
                    if bonded_in_either.contains(&key) { Self::CORE_REACH_SHARE } else { Self::CONTACT_REACH_SHARE };

                pairs.first_atoms.push(first);
                pairs.second_atoms.push(second);
                pairs.atom_reaches.push(reach_share * radius_sum);
                pairs.molecule_reaches.push(
                    (Self::CONTACT_REACH_SHARE * radius_sum)
                        .max(product_rest_length_by_pair.get(&key).copied().unwrap_or(0.0)),
                );
                pairs.stiffnesses.push(reduced_mass * Self::CORE_RATE * Self::CORE_RATE);
            }
        }

        pairs
    }

    pub(crate) fn len(&self) -> usize {
        self.first_atoms.len()
    }

    pub(crate) fn separation_squared(&self, positions: &[f64], pair_index: usize) -> f64 {
        let separation = Self::separation(positions, self.first_atoms[pair_index], self.second_atoms[pair_index]);

        separation[0] * separation[0] + separation[1] * separation[1] + separation[2] * separation[2]
    }

    pub(crate) fn molecule_reach(&self, pair_index: usize) -> f64 {
        self.molecule_reaches[pair_index]
    }

    pub(crate) fn push(
        &self,
        pair_index: usize,
        grouping: &mut MoleculeGrouping,
        grouping_share: f64,
        system: &mut MolecularSystem,
    ) {
        let first = self.first_atoms[pair_index];
        let second = self.second_atoms[pair_index];
        let first_molecule = grouping.molecule_index_by_atom[first];
        let second_molecule = grouping.molecule_index_by_atom[second];
        let whole_molecule_share = if first_molecule == second_molecule { 0.0 } else { grouping_share };
        let atom_reach = self.atom_reaches[pair_index];
        let reach = atom_reach + whole_molecule_share * (self.molecule_reaches[pair_index] - atom_reach);
        let separation = Self::separation(&system.positions, first, second);
        let squared = separation[0] * separation[0] + separation[1] * separation[1] + separation[2] * separation[2];
        let distance = squared.sqrt().max(Self::MIN_DISTANCE);

        if distance >= reach {
            return;
        }

        let overlap_over_distance = (reach - distance) / distance;
        let atom_push = (1.0 - whole_molecule_share) * self.stiffnesses[pair_index] * overlap_over_distance;

        for (axis, component) in separation.iter().enumerate() {
            system.forces[first * 3 + axis] -= atom_push * component;
            system.forces[second * 3 + axis] += atom_push * component;
        }

        if whole_molecule_share > 0.0 {
            grouping.add_push(
                first_molecule,
                second_molecule,
                whole_molecule_share * overlap_over_distance,
                separation,
                Self::CORE_RATE,
            );
        }
    }

    fn separation(positions: &[f64], first: usize, second: usize) -> [f64; 3] {
        [
            positions[second * 3] - positions[first * 3],
            positions[second * 3 + 1] - positions[first * 3 + 1],
            positions[second * 3 + 2] - positions[first * 3 + 2],
        ]
    }
}
