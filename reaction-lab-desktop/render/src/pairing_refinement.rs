use std::collections::HashMap;

use crate::atom_pair::AtomPair;
use crate::bench_layout::BenchLayout;
use crate::bond_changes::BondChanges;
use crate::pairing_score::PairingScore;
use crate::posed_points::PosedPoints;
use crate::three_math::distance_squared_between;

pub(crate) struct PairingRefinement<'a> {
    product_by_reactant: HashMap<usize, usize>,
    reactant_bonds_by_atom: HashMap<usize, Vec<usize>>,
    before: &'a BenchLayout,
    after: &'a BenchLayout,
    product_bond_by_ends: &'a HashMap<(usize, usize), usize>,
    gathered: &'a PosedPoints,
}

impl<'a> PairingRefinement<'a> {
    const MAX_PASSES: usize = 6;
    const TRAVEL_EPSILON: f64 = 1e-6;

    pub(crate) fn refined(
        atom_pairs: &[AtomPair],
        reactant_bonds: &[usize],
        before: &'a BenchLayout,
        after: &'a BenchLayout,
        product_bond_by_ends: &'a HashMap<(usize, usize), usize>,
        gathered: &'a PosedPoints,
    ) -> Vec<AtomPair> {
        let mut reactant_bonds_by_atom: HashMap<usize, Vec<usize>> = HashMap::new();

        for &index in reactant_bonds {
            let bond = &before.bonds[index];

            reactant_bonds_by_atom.entry(bond.from).or_default().push(index);
            reactant_bonds_by_atom.entry(bond.to).or_default().push(index);
        }

        let mut refinement = Self {
            product_by_reactant: atom_pairs.iter().map(|pair| (pair.reactant, pair.product)).collect(),
            reactant_bonds_by_atom,
            before,
            after,
            product_bond_by_ends,
            gathered,
        };
        let reactants: Vec<usize> = atom_pairs.iter().map(|pair| pair.reactant).collect();
        let mut pass = 0;

        while pass < Self::MAX_PASSES && refinement.swap_pairs_once(&reactants) {
            pass += 1;
        }

        reactants
            .iter()
            .map(|&reactant| AtomPair { reactant, product: refinement.product_by_reactant[&reactant] })
            .collect()
    }

    fn swap_pairs_once(&mut self, reactants: &[usize]) -> bool {
        let mut improved = false;

        for first in 0..reactants.len() {
            for second in first + 1..reactants.len() {
                if self.before.atoms[reactants[first]].symbol == self.before.atoms[reactants[second]].symbol
                    && self.swap_if_better(reactants[first], reactants[second])
                {
                    improved = true;
                }
            }
        }

        improved
    }

    fn swap_if_better(&mut self, first: usize, second: usize) -> bool {
        let before = self.score_around(first, second);

        self.swap_partners(first, second);

        let after = self.score_around(first, second);

        if after.surviving_bonds > before.surviving_bonds
            || (after.surviving_bonds == before.surviving_bonds
                && after.travel_squared < before.travel_squared - Self::TRAVEL_EPSILON)
        {
            return true;
        }

        self.swap_partners(first, second);

        false
    }

    fn score_around(&self, first: usize, second: usize) -> PairingScore {
        let mut bonds: Vec<usize> = Vec::new();

        for atom in [first, second] {
            for &bond in self.reactant_bonds_by_atom.get(&atom).map(Vec::as_slice).unwrap_or(&[]) {
                if !bonds.contains(&bond) {
                    bonds.push(bond);
                }
            }
        }

        let surviving_bonds = bonds
            .iter()
            .filter(|&&bond| {
                BondChanges::survives(
                    &self.before.bonds[bond],
                    &self.after.bonds,
                    &self.product_by_reactant,
                    self.product_bond_by_ends,
                )
            })
            .count();

        PairingScore { surviving_bonds, travel_squared: self.travel_squared_of(first) + self.travel_squared_of(second) }
    }

    fn travel_squared_of(&self, reactant: usize) -> f64 {
        distance_squared_between(
            self.gathered.reactant(reactant),
            self.gathered.product(self.product_by_reactant[&reactant]),
        )
    }

    fn swap_partners(&mut self, first: usize, second: usize) {
        if let (Some(&first_product), Some(&second_product)) =
            (self.product_by_reactant.get(&first), self.product_by_reactant.get(&second))
        {
            self.product_by_reactant.insert(first, second_product);
            self.product_by_reactant.insert(second, first_product);
        }
    }
}
