use std::collections::HashSet;

use crate::bond_bend::BondBend;
use crate::bond_parameters::BondParameters;
use crate::indexed_bond::IndexedBond;
use crate::morse_bond::MorseBond;
use crate::simulated_atom::SimulatedAtom;

#[derive(Clone, Debug)]
pub(crate) struct BondingPicture {
    pub(crate) bonds: Vec<MorseBond>,
    pub(crate) bends: Vec<BondBend>,
    pub(crate) anti_bonds: Vec<MorseBond>,
}

impl BondingPicture {
    const RADIANS_PER_TIME_UNIT_PER_WAVENUMBER: f64 = 0.0188365;
    const BEND_STIFFNESS: f64 = 330.0;
    const ANTI_BONDING_SHARE: f64 = 0.1;
    const LINEAR_COSINE: f64 = -0.985;
    const MIN_SINE_SQUARED: f64 = 0.05;
    const PAIR_KEY_STRIDE: usize = 4096;
    const MIN_LENGTH_SQUARED: f64 = 1e-18;

    pub(crate) fn of(bonds: &[IndexedBond], atoms: &[SimulatedAtom], rest: &[f64]) -> Self {
        let morse_bonds: Vec<MorseBond> = bonds.iter().map(|bond| Self::morse_bond_of(bond, atoms, rest)).collect();
        let bends = Self::bends_of(&morse_bonds, atoms.len(), rest);

        Self { bonds: morse_bonds, bends, anti_bonds: Vec::new() }
    }

    pub(crate) fn with_anti_bonding(&self, other: &Self) -> Self {
        let held = self.held_pairs();

        Self {
            bonds: self.bonds.clone(),
            bends: self.bends.clone(),
            anti_bonds: other
                .bonds
                .iter()
                .filter(|bond| !held.contains(&Self::pair_key(bond.first, bond.second)))
                .copied()
                .collect(),
        }
    }

    pub(crate) fn add_gradient(&self, positions: &[f64], gradient: &mut [f64], anti_bonding_weight: f64) {
        for bond in &self.bonds {
            Self::add_morse_gradient(bond, positions, gradient);
        }

        for bend in &self.bends {
            Self::add_bend_gradient(bend, positions, gradient);
        }

        if anti_bonding_weight <= 0.0 {
            return;
        }

        for bond in &self.anti_bonds {
            Self::add_anti_bonding_gradient(bond, positions, gradient, anti_bonding_weight);
        }
    }

    pub(crate) fn dissociation_sum(&self) -> f64 {
        self.bonds.iter().fold(0.0, |sum, bond| sum + bond.dissociation)
    }

    pub(crate) fn rebonding_atom_indices(&self, product: &Self) -> HashSet<usize> {
        let reactant_pairs: HashSet<usize> =
            self.bonds.iter().map(|bond| Self::pair_key(bond.first, bond.second)).collect();
        let product_pairs: HashSet<usize> =
            product.bonds.iter().map(|bond| Self::pair_key(bond.first, bond.second)).collect();

        self.bonds
            .iter()
            .filter(|bond| !product_pairs.contains(&Self::pair_key(bond.first, bond.second)))
            .chain(
                product.bonds.iter().filter(|bond| !reactant_pairs.contains(&Self::pair_key(bond.first, bond.second))),
            )
            .flat_map(|bond| [bond.first, bond.second])
            .collect()
    }

    pub(crate) fn pair_key(first: usize, second: usize) -> usize {
        if first < second { first * Self::PAIR_KEY_STRIDE + second } else { second * Self::PAIR_KEY_STRIDE + first }
    }

    pub(crate) fn distance_between(positions: &[f64], first: usize, second: usize) -> f64 {
        let mut squared = Self::MIN_LENGTH_SQUARED;

        for axis in 0..3 {
            let separation = positions[second * 3 + axis] - positions[first * 3 + axis];

            squared += separation * separation;
        }

        squared.sqrt()
    }

    fn held_pairs(&self) -> HashSet<usize> {
        self.bonds
            .iter()
            .map(|bond| Self::pair_key(bond.first, bond.second))
            .chain(self.bends.iter().map(|bend| Self::pair_key(bend.outer, bend.other_outer)))
            .collect()
    }

    fn morse_bond_of(bond: &IndexedBond, atoms: &[SimulatedAtom], rest: &[f64]) -> MorseBond {
        let first = &atoms[bond.first];
        let second = &atoms[bond.second];
        let parameters = BondParameters::of(&first.symbol, &second.symbol, bond.kind);
        let reduced_mass = (first.mass * second.mass) / (first.mass + second.mass);
        let omega = Self::RADIANS_PER_TIME_UNIT_PER_WAVENUMBER * parameters.stretch_wavenumber;

        MorseBond {
            first: bond.first,
            second: bond.second,
            dissociation: parameters.dissociation_kilojoules_per_mole,
            rest_length: Self::distance_between(rest, bond.first, bond.second),
            steepness: ((reduced_mass * omega * omega) / (2.0 * parameters.dissociation_kilojoules_per_mole)).sqrt(),
        }
    }

    fn bends_of(bonds: &[MorseBond], atom_count: usize, rest: &[f64]) -> Vec<BondBend> {
        let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); atom_count];
        let mut bends = Vec::new();

        for bond in bonds {
            neighbors[bond.first].push(bond.second);
            neighbors[bond.second].push(bond.first);
        }

        for (center, around) in neighbors.iter().enumerate() {
            for first in 0..around.len() {
                for second in first + 1..around.len() {
                    bends.push(Self::bend_of(around[first], center, around[second], rest));
                }
            }
        }

        bends
    }

    fn bend_of(outer: usize, center: usize, other_outer: usize, rest: &[f64]) -> BondBend {
        let rest_cosine = Self::cosine_at(rest, outer, center, other_outer);
        let linear = rest_cosine < Self::LINEAR_COSINE;
        let stiffness = if linear {
            Self::BEND_STIFFNESS
        } else {
            Self::BEND_STIFFNESS / (1.0 - rest_cosine * rest_cosine).max(Self::MIN_SINE_SQUARED)
        };

        BondBend { outer, center, other_outer, rest_cosine, linear, stiffness }
    }

    fn add_morse_gradient(bond: &MorseBond, positions: &[f64], gradient: &mut [f64]) {
        let length = Self::distance_between(positions, bond.first, bond.second);
        let decay = (-bond.steepness * (length - bond.rest_length)).exp();

        Self::add_pair_gradient(
            gradient,
            positions,
            bond,
            (2.0 * bond.dissociation * bond.steepness * decay * (1.0 - decay)) / length,
        );
    }

    fn add_anti_bonding_gradient(bond: &MorseBond, positions: &[f64], gradient: &mut [f64], weight: f64) {
        let length = Self::distance_between(positions, bond.first, bond.second);
        let decay = (-bond.steepness * (length - bond.rest_length)).exp();
        let half = 0.5 * Self::ANTI_BONDING_SHARE * bond.dissociation * weight;

        Self::add_pair_gradient(
            gradient,
            positions,
            bond,
            (-2.0 * bond.steepness * half * (decay * decay + decay)) / length,
        );
    }

    fn add_bend_gradient(bend: &BondBend, positions: &[f64], gradient: &mut [f64]) {
        let (outer, center, other_outer) = (bend.outer, bend.center, bend.other_outer);
        let mut to_outer = [0.0; 3];
        let mut to_other_outer = [0.0; 3];
        let mut dot = 0.0;
        let mut outer_squared = Self::MIN_LENGTH_SQUARED;
        let mut other_outer_squared = Self::MIN_LENGTH_SQUARED;

        for axis in 0..3 {
            to_outer[axis] = positions[outer * 3 + axis] - positions[center * 3 + axis];
            to_other_outer[axis] = positions[other_outer * 3 + axis] - positions[center * 3 + axis];
            dot += to_outer[axis] * to_other_outer[axis];
            outer_squared += to_outer[axis] * to_outer[axis];
            other_outer_squared += to_other_outer[axis] * to_other_outer[axis];
        }

        let length_product = (outer_squared * other_outer_squared).sqrt();
        let cosine = dot / length_product;
        let slope = if bend.linear { bend.stiffness } else { bend.stiffness * (cosine - bend.rest_cosine) };

        for axis in 0..3 {
            let outer_component =
                slope * (to_other_outer[axis] / length_product - (cosine * to_outer[axis]) / outer_squared);
            let other_outer_component =
                slope * (to_outer[axis] / length_product - (cosine * to_other_outer[axis]) / other_outer_squared);

            gradient[outer * 3 + axis] += outer_component;
            gradient[other_outer * 3 + axis] += other_outer_component;
            gradient[center * 3 + axis] -= outer_component + other_outer_component;
        }
    }

    fn add_pair_gradient(gradient: &mut [f64], positions: &[f64], bond: &MorseBond, slope_over_length: f64) {
        for axis in 0..3 {
            let component = slope_over_length * (positions[bond.second * 3 + axis] - positions[bond.first * 3 + axis]);

            gradient[bond.first * 3 + axis] -= component;
            gradient[bond.second * 3 + axis] += component;
        }
    }

    fn cosine_at(positions: &[f64], outer: usize, center: usize, other_outer: usize) -> f64 {
        let mut dot = 0.0;

        for axis in 0..3 {
            dot += (positions[outer * 3 + axis] - positions[center * 3 + axis])
                * (positions[other_outer * 3 + axis] - positions[center * 3 + axis]);
        }

        dot / (Self::distance_between(positions, outer, center)
            * Self::distance_between(positions, other_outer, center))
    }
}
