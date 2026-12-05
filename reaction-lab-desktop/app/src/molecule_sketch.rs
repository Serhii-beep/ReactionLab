use serde::{Deserialize, Serialize};

use crate::sketch_atom::SketchAtom;
use crate::sketch_bond::SketchBond;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub(crate) struct MoleculeSketch {
    pub(crate) atoms: Vec<SketchAtom>,
    pub(crate) bonds: Vec<SketchBond>,
}

impl MoleculeSketch {
    pub(crate) const BOND_ORDERS: [u8; 3] = [1, 2, 3];
    const HYDROGEN: &str = "H";

    pub(crate) fn is_valid(&self) -> bool {
        let count = self.atoms.len();

        self.bonds.iter().all(|bond| bond.from < count && bond.to < count && Self::BOND_ORDERS.contains(&bond.order))
    }

    pub(crate) fn highest_key(&self) -> Option<u64> {
        self.atoms.iter().map(|atom| atom.key).max()
    }

    pub(crate) fn index_of_key(&self, key: u64) -> Option<usize> {
        self.atoms.iter().position(|atom| atom.key == key)
    }

    pub(crate) fn key_at(&self, index: usize) -> Option<u64> {
        self.atoms.get(index).map(|atom| atom.key)
    }

    pub(crate) fn bond_between(&self, first: usize, second: usize) -> Option<&SketchBond> {
        self.bonds
            .iter()
            .find(|bond| (bond.from == first && bond.to == second) || (bond.from == second && bond.to == first))
    }

    pub(crate) fn with_atom(&self, symbol: &str, attach_to: Option<usize>, order: u8, key: u64) -> Self {
        let index = self.atoms.len();

        if attach_to.is_some_and(|owner| owner >= self.atoms.len()) {
            return self.clone();
        }

        let mut next = self.clone();

        next.atoms.push(SketchAtom { key, symbol: symbol.to_string(), formal_charge: None });

        if let Some(owner) = attach_to {
            next.bonds.push(SketchBond { from: owner, to: index, order });
        }

        next
    }

    pub(crate) fn with_bond(&self, first: usize, second: usize, order: u8) -> Self {
        let existing = self.bond_between(first, second).copied();

        if first == second
            || first >= self.atoms.len()
            || second >= self.atoms.len()
            || existing.is_some_and(|bond| bond.order == order)
        {
            return self.clone();
        }

        let mut next = self.clone();

        match existing {
            Some(existing) => {
                if let Some(bond) = next.bonds.iter_mut().find(|bond| **bond == existing) {
                    bond.order = order;
                }
            }
            None => next.bonds.push(SketchBond { from: first, to: second, order }),
        }

        next
    }

    pub(crate) fn without_bond(&self, first: usize, second: usize) -> Self {
        let mut next = self.clone();

        if let Some(existing) = self.bond_between(first, second).copied() {
            next.bonds.retain(|bond| *bond != existing);
        }

        next
    }

    pub(crate) fn without_atom(&self, removed: usize) -> Self {
        if removed >= self.atoms.len() {
            return self.clone();
        }

        let shifted = |index: usize| if index > removed { index - 1 } else { index };

        Self {
            atoms: self
                .atoms
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != removed)
                .map(|(_, atom)| atom.clone())
                .collect(),
            bonds: self
                .bonds
                .iter()
                .filter(|bond| bond.from != removed && bond.to != removed)
                .map(|bond| SketchBond { from: shifted(bond.from), to: shifted(bond.to), order: bond.order })
                .collect(),
        }
    }

    pub(crate) fn with_formal_charge(&self, charged: usize, formal_charge: Option<i32>) -> Self {
        let mut next = self.clone();

        if let Some(atom) = next.atoms.get_mut(charged) {
            atom.formal_charge = formal_charge;
        }

        next
    }

    pub(crate) fn with_hydrogens(&self, open_valences: &[u32], first_key: u64) -> Self {
        let mut filled = self.clone();
        let mut key = first_key;

        for (atom, open) in open_valences.iter().enumerate() {
            for _ in 0..*open {
                filled = filled.with_atom(Self::HYDROGEN, Some(atom), 1, key);
                key += 1;
            }
        }

        filled
    }

    pub(crate) fn is_connected(&self) -> bool {
        let count = self.atoms.len();
        let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); count];
        let mut reached = vec![false; count];
        let mut queue: Vec<usize> = Vec::new();

        for bond in &self.bonds {
            neighbors[bond.from].push(bond.to);
            neighbors[bond.to].push(bond.from);
        }

        if count > 0 {
            reached[0] = true;
            queue.push(0);
        }

        let mut head = 0;

        while head < queue.len() {
            for &neighbor in &neighbors[queue[head]] {
                if !reached[neighbor] {
                    reached[neighbor] = true;
                    queue.push(neighbor);
                }
            }

            head += 1;
        }

        queue.len() == count
    }

    pub(crate) fn neighbor_symbols_of(&self, index: usize) -> Vec<String> {
        self.bonds
            .iter()
            .filter_map(|bond| {
                if bond.from == index {
                    self.atoms.get(bond.to).map(|atom| atom.symbol.clone())
                } else if bond.to == index {
                    self.atoms.get(bond.from).map(|atom| atom.symbol.clone())
                } else {
                    None
                }
            })
            .collect()
    }
}
