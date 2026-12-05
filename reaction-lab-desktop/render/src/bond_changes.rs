use std::collections::HashMap;

use crate::atom_pair::AtomPair;
use crate::placed_bond::PlacedBond;
use crate::surviving_bond::SurvivingBond;

pub(crate) struct BondChanges {
    pub(crate) breaking: Vec<usize>,
    pub(crate) surviving: Vec<SurvivingBond>,
    pub(crate) forming: Vec<usize>,
}

impl BondChanges {
    pub(crate) fn index_by_ends(bonds: &[PlacedBond], members: &[usize]) -> HashMap<(usize, usize), usize> {
        let mut bond_by_ends = HashMap::new();

        for &index in members {
            let bond = &bonds[index];

            bond_by_ends.insert((bond.from, bond.to), index);
            bond_by_ends.insert((bond.to, bond.from), index);
        }

        bond_by_ends
    }

    pub(crate) fn classify(
        reactant_bonds: &[PlacedBond],
        reactant_members: &[usize],
        product_members: &[usize],
        product_bond_by_ends: &HashMap<(usize, usize), usize>,
        atom_pairs: &[AtomPair],
    ) -> Self {
        let product_by_reactant: HashMap<usize, usize> =
            atom_pairs.iter().map(|pair| (pair.reactant, pair.product)).collect();
        let mut surviving_products = Vec::new();
        let mut breaking = Vec::new();
        let mut surviving = Vec::new();

        for &index in reactant_members {
            match Self::product_bond_on_same_ends(&reactant_bonds[index], &product_by_reactant, product_bond_by_ends) {
                None => breaking.push(index),
                Some(counterpart) => {
                    surviving.push(SurvivingBond { reactant: index, product: counterpart });
                    surviving_products.push(counterpart);
                }
            }
        }

        Self {
            breaking,
            surviving,
            forming: product_members.iter().copied().filter(|index| !surviving_products.contains(index)).collect(),
        }
    }

    pub(crate) fn survives(
        bond: &PlacedBond,
        product_bonds: &[PlacedBond],
        product_by_reactant: &HashMap<usize, usize>,
        product_bond_by_ends: &HashMap<(usize, usize), usize>,
    ) -> bool {
        Self::product_bond_on_same_ends(bond, product_by_reactant, product_bond_by_ends)
            .is_some_and(|counterpart| product_bonds[counterpart].kind == bond.kind)
    }

    fn product_bond_on_same_ends(
        bond: &PlacedBond,
        product_by_reactant: &HashMap<usize, usize>,
        product_bond_by_ends: &HashMap<(usize, usize), usize>,
    ) -> Option<usize> {
        let from = product_by_reactant.get(&bond.from)?;
        let to = product_by_reactant.get(&bond.to)?;

        product_bond_by_ends.get(&(*from, *to)).copied()
    }
}
